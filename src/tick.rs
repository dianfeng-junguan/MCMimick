use crate::{registry::BlockRegistry, world::World};

///
pub trait Tickable {
    fn tick(&mut self, world:&mut World, block_registry:&BlockRegistry);
}
