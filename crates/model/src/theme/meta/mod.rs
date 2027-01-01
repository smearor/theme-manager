//! Theme metadata: the non-fragment vocabulary a `Theme` carries
//! (name, mode, preview info, follow opt-in).

mod follow;
mod info;
mod mode;
mod name;

pub use follow::FollowConfig;
pub use info::ThemeInfo;
pub use mode::ThemeMode;
pub use name::ThemeName;
