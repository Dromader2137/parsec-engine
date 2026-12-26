//! Module responsible for storing and getting global state.

mod data;
pub mod resource;

use std::{
    any::{Any, TypeId, type_name},
    collections::{HashMap, HashSet},
};

use crate::ecs::resources::{
    data::ResourceData,
    resource::{Resource, ResourceMut},
};

/// Marks a type as a resource that can be stored in a global storage.
pub trait ResourceMarker: Send + Sync + 'static {
    /// Returns the unique type identifier of this resource.
    fn resource_id(&self) -> TypeId;
    /// Erases this resource into a boxed [`Any`] trait object.
    fn as_any(self: Box<Self>) -> Box<dyn Any + Send + Sync + 'static>;
}

impl<T: Send + Sync + 'static> ResourceMarker for T {
    fn resource_id(&self) -> TypeId { self.type_id() }
    fn as_any(self: Box<Self>) -> Box<dyn Any + Send + Sync + 'static> { self }
}

/// Global storage that owns resources and tracks the dependencies between them.
#[derive(Debug)]
pub struct Resources {
    resources: HashMap<TypeId, ResourceData>,
}

fn check_circularity(
    node_id: TypeId,
    target_id: TypeId,
    resources: &HashMap<TypeId, ResourceData>,
) -> bool {
    if node_id == target_id {
        return true;
    };
    let Some(resource) = resources.get(&node_id) else {
        return false;
    };
    let mut ret = false;
    for dependency in resource.dependencies.iter() {
        ret |= check_circularity(*dependency, target_id, resources);
    }
    ret
}

impl Default for Resources {
    fn default() -> Self { Self::new() }
}

impl Resources {
    pub(crate) fn new() -> Self { Self { resources: HashMap::new() } }

    /// Adds `resource` to global storage. If a resource of type `R` already exists it is
    /// replaced.
    pub fn add<R: ResourceMarker>(&mut self, resource: R) { self.add_boxed(Box::new(resource)); }

    /// Adds a box containing `resource` to global storage.
    fn add_boxed(&mut self, resource: Box<dyn ResourceMarker>) {
        let type_id = (*resource).resource_id();
        self.resources.insert(type_id, ResourceData::new_any(resource));
    }

    /// Records that resource `R` depends on resource `D`.
    ///
    /// # Errors
    ///
    /// - [`ResourceError::CircularityNotAllowed`] if adding the dependency would create a
    ///   dependency cycle.
    /// - [`ResourceError::ResourceNotFound`] if resource `R` or resource `D` is not present in
    ///   the storage.
    pub fn add_dependency<R: ResourceMarker, D: ResourceMarker>(
        &mut self,
    ) -> Result<(), ResourceError> {
        let dependency_id = TypeId::of::<D>();
        let resource_id = TypeId::of::<R>();
        if check_circularity(dependency_id, resource_id, &self.resources) {
            return Err(ResourceError::CircularityNotAllowed);
        }
        let resource = self
            .resources
            .get_mut(&resource_id)
            .ok_or(ResourceError::ResourceNotFound(type_name::<R>()))?;
        resource.dependencies.insert(dependency_id);
        let dependency = self
            .resources
            .get_mut(&dependency_id)
            .ok_or(ResourceError::ResourceNotFound(type_name::<D>()))?;
        dependency.depended_on.insert(resource_id);
        Ok(())
    }

    /// Gets the resource of type `R`.
    pub fn get<'a, R: ResourceMarker>(&'a self) -> Option<Resource<'a, R>> {
        let resource_id = TypeId::of::<R>();
        let ResourceData { data, borrowing_stats, .. } = &self.resources.get(&resource_id)?;
        let value = data.downcast_ref()?;
        Resource::new(value, borrowing_stats.clone()).ok()
    }

    /// Gets the resource of type `R` mutably.
    pub fn get_mut<'a, R: ResourceMarker>(&'a self) -> Option<ResourceMut<'a, R>> {
        let resource_id = TypeId::of::<R>();
        let ResourceData { data, borrowing_stats, .. } = &self.resources.get(&resource_id)?;
        let value = data.downcast_ref()?;
        ResourceMut::new(value, borrowing_stats.clone()).ok()
    }

    /// Gets a mutable borrow of resource `R`, inserting `res` first if no resource of that type
    /// exists yet.
    ///
    /// # Panics
    ///
    /// Panics if a resource of type `R` already exists but cannot be mutably borrowed (for
    /// example, because it is currently borrowed elsewhere), or if the stored resource's type
    /// identifier does not match `TypeId::of::<R>()`.
    pub fn get_add<'a, R: ResourceMarker>(&'a mut self, res: R) -> ResourceMut<'a, R> {
        let resource_id = TypeId::of::<R>();
        if !self.resources.contains_key(&resource_id) {
            self.add(res);
        }
        // UNWRAP: can't fail, because the line above adds a  resource of type R.
        #[allow(clippy::unwrap_used)]
        self.get_mut().unwrap()
    }

    /// Removes the resource of type `R`.
    ///
    /// # Errors
    ///
    /// - [`ResourceError::ResourceNotFound`] if there is no resource of type `R` in the
    ///   storage, or if a resource dependency or dependent is missing while unlinking it.
    /// - [`ResourceError::ResourceDependedOn`] if other resources depend on the resource of
    ///   type `R`, so it cannot be removed.
    pub fn remove<R: ResourceMarker>(&mut self) -> Result<(), ResourceError> {
        let type_id = TypeId::of::<R>();
        let resource = self
            .resources
            .get(&type_id)
            .ok_or(ResourceError::ResourceNotFound(type_name::<R>()))?;
        if !resource.depended_on.is_empty() {
            return Err(ResourceError::ResourceDependedOn);
        }
        let mut resource = self
            .resources
            .remove(&type_id)
            .ok_or(ResourceError::ResourceNotFound(type_name::<R>()))?;
        for dependency_id in resource.dependencies.drain() {
            let dependency = self
                .resources
                .get_mut(&dependency_id)
                .ok_or(ResourceError::ResourceNotFound(type_name::<R>()))?;
            dependency.depended_on.remove(&type_id);
        }
        for dependent_id in resource.depended_on.drain() {
            let dependent = self
                .resources
                .get_mut(&dependent_id)
                .ok_or(ResourceError::ResourceNotFound(type_name::<R>()))?;
            dependent.dependencies.remove(&type_id);
        }
        Ok(())
    }
}

fn resource_toposort(
    node_id: TypeId,
    resources: &HashMap<TypeId, ResourceData>,
    order: &mut Vec<TypeId>,
    visited: &mut HashSet<TypeId>,
) {
    visited.insert(node_id);
    let Some(resource) = resources.get(&node_id) else {
        return;
    };
    for dependency in resource.depended_on.iter() {
        if visited.contains(dependency) {
            continue;
        }
        resource_toposort(*dependency, resources, order, visited);
    }
    order.push(node_id);
}

impl Drop for Resources {
    fn drop(&mut self) {
        let mut visited = HashSet::new();
        let mut deletion_order = Vec::new();
        for key in self.resources.keys() {
            if visited.contains(key) {
                continue;
            }
            resource_toposort(*key, &self.resources, &mut deletion_order, &mut visited);
        }

        for key in deletion_order {
            self.resources.remove(&key);
        }
    }
}

/// Errors that can occur when borrowing, adding, removing, or linking resources.
#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResourceError {
    /// A shared borrow of the resource could not be acquired.
    #[error("failed to borrow resource")]
    UnableToBorrow,
    /// A mutable borrow of the resource could not be acquired.
    #[error("failed to mutably borrow resource")]
    UnableToBorrowMutably,
    /// A resource of the requested type already exists in storage.
    #[error("resource of this type already exists")]
    ResourceAlreadyExists,
    /// The resource is also stored somewhere else and cannot be uniquely owned.
    #[error("resource of this type is also stored somewhere else")]
    ResourceNotUnique,
    /// No resource with the given type name exists in storage.
    #[error("resource '{0}' not found")]
    ResourceNotFound(&'static str),
    /// Other resources depend on this resource, so it cannot be removed.
    #[error("other resources depend on this one so it can't be deleted")]
    ResourceDependedOn,
    /// Adding the dependency would introduce a cycle between resources.
    #[error("circular resource dependencies are not allowed")]
    CircularityNotAllowed,
}
