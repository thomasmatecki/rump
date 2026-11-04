/*
  ██████╗ ██╗   ██╗███╗   ███╗██████╗
  ██╔══██╗██║   ██║████╗ ████║██╔══██╗
  ██████╔╝██║   ██║██╔████╔██║██████╔╝
  ██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
  ██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
  ╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
*/

//! A boolean expression database. [`core`] is shared by the [`server`],
//! which owns the index, and the [`client`], which sends it commands.

pub mod client;
pub mod core;
pub mod server;
