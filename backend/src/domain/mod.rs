pub mod heir;
pub mod estate;
pub mod share;

pub use heir::{Heir, HeirCategory, HeirSet, HeirType, IndividualHeir};
pub use estate::Estate;
pub use share::{Share, ShareType};
