use crate::world::World;

///
pub trait Tickable {
    fn tick(&mut self, world:&World);
}
