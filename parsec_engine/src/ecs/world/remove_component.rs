use crate::ecs::world::archetype::{ArchetypeError, ArchetypeId};

pub trait RemoveComponent: Send + Sync + 'static {
    fn archetype_id() -> Result<ArchetypeId, ArchetypeError>
    where
        Self: Sized;
}
