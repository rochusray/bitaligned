mod bitwise;
mod index;
mod primitives;
mod sequencial;

pub use bitwise::Bitwise;
pub use index::{BitIndex, panic_index_out_of_bounds};
pub use sequencial::Sequencial;
