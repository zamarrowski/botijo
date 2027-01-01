//! Bots from an address, for an `<img>`, a README or a page in any language.
//!
//! The end of the path is the name and the rest of the options go in the query:
//! `/bots/ada?state=love&color=sky`. [`serve`] answers with the bot that an
//! address describes, [`url`] writes the address of a bot and [`options_in`]
//! reads it.
//!
//! It is the same address as on the web, so both can share their servers.

mod escape;
mod params;
mod serve;
mod url;

pub use params::options_in;
pub use serve::{Request, Response, serve};
pub use url::url;
