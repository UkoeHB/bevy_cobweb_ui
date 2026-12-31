#![cfg_attr(docsrs, feature(doc_auto_cfg))]
#![allow(rustdoc::redundant_explicit_links)]
#![doc = include_str!("../README.md")]
#[allow(unused_imports)]
use crate as bevy_cobweb_ui_core;

mod app_load_ext;
mod cache;
mod cob_asset_loader;
#[cfg(feature = "editor")]
pub mod editor;
mod extract;
mod load_ext;
mod load_progress;
mod loadable;
mod plugin;
mod scene;
#[cfg(feature = "ui")]
pub mod ui;

pub(crate) use cob_asset_loader::*;
pub(crate) use extract::*;

pub mod cob
{
    pub use cobweb_asset_format::prelude::*;
}

pub mod prelude
{
    pub use cobweb_asset_format::prelude::{SceneFile, ScenePath, SceneRef};

    pub use crate::app_load_ext::*;
    pub use crate::cache::*;
    pub use crate::load_ext::*;
    pub use crate::load_progress::*;
    pub use crate::loadable::*;
    pub use crate::plugin::*;
    pub use crate::scene::*;
    pub use crate::{
        __cob_embedded_path_construction,
        __cob_embedded_path_for_cobfile,
        __cob_embedded_path,
        load_local,
        local
    };
}


//-------------------------------------------------------------------------------------------------------------------

use std::path::{Path, PathBuf};

#[doc(hidden)]
pub fn __cob_embedded_path_construction(
    crate_name: &str,
    src_prefix: &str,
    parent_path: Option<&Path>,
    end_path: impl AsRef<str>,
) -> PathBuf {
    let mut maybe_parent = parent_path;
    let after_src = loop {
        let Some(parent) = maybe_parent else {
            panic!("Failed to find src_prefix {src_prefix:?} in {parent_path:?}")
        };
        if parent.ends_with(src_prefix) {
            break parent_path.unwrap().strip_prefix(parent).unwrap();
        }
        maybe_parent = parent.parent();
    };
    let asset_path = after_src.join(end_path.as_ref());
    Path::new(crate_name).join(asset_path)
}

/// Used by [`load_local`] and [`local`].
#[doc(hidden)]
#[macro_export]
macro_rules! __cob_embedded_path_for_cobfile {
    ($cobfile: ident) => {{
        let crate_name = module_path!().split(':').next().unwrap_or(module_path!());
        let pathbuf = __cob_embedded_path_construction(
            crate_name,
            "src",
            // Strip current filename in case we are in a plugin file that is sibling to our
            // code file that pairs with the cob file being embedded.
            std::path::PathBuf::from(file!()).parent(),
            $cobfile,
        );
        let path = pathbuf
            .into_os_string()
            .into_string()
            .expect("only valid paths can be used");

        "embedded://".to_owned() + &path
    }};
}

/// Used by [`load_local`] and [`local`].
#[doc(hidden)]
#[macro_export]
macro_rules! __cob_embedded_path {
    () => {{
        let cobfile = file!()
            .rsplit_once("/")
            .map(|(_path, file)| file)
            .expect("file is under src/")
            .strip_suffix(".rs")
            .expect("is rust file")
            .to_owned()
            + ".cob";
        __cob_embedded_path_for_cobfile!(cobfile)
    }};
}

/// Adds a 'local' cob file to the [`App`].
///
/// A local file has the same name as the file where `load_local` is called and sits in the same directory.
///
/// Example hierarchy:
/*
```
/src
    /ui
        hud.cob   // local cob file for use in `hud.rs`
        hud.rs
```
*/
///
/// `load_local!()` requires the name of the `cob` file, which must be the same as the rust file that will
/// use scenes from it. It's needed because `include_bytes!()` requires a string literal for the filename. It
/// also allows us to load local files from a plugin in one submodule of a parent module instead of requiring
/// a plugin for every UI file.
///
/// Example:
/*
```
/src
    /ui
        hud.cob
        hud.rs
        settings.cob
        settings.rs
        mod.rs
        plugin.rs
            load_local!(app, "hud.cob")
            load_local!(app, "settings.cob")
```
*/
///
/// Use the [`local`] macro to spawn a scene from the local cob file.
///
/// Example:
/*
```
fn build_ui(mut c: Commands, mut s: SceneBuilder)
{
    c.spawn(Camera2d);
    c.ui_root()
        .spawn_scene_simple(local!("hello_world"), &mut s);
}
```
*/
#[macro_export]
macro_rules! load_local {
    ($app: ident, $cobfile: literal) => {{
        bevy::asset::embedded_asset!($app, $cobfile);

        use bevy_cobweb_ui::prelude::LoadedCobAssetFilesAppExt;
        let cobfile = $cobfile;
        $app.load(__cob_embedded_path_for_cobfile!(cobfile));
    }};
}

/// See [`load_local`].
#[macro_export]
macro_rules! local {
    ($scene: literal) => {{
        (__cob_embedded_path!(), $scene)
    }};
}

//-------------------------------------------------------------------------------------------------------------------
