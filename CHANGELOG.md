# Changelog

## 0.25.0

- Update to bevy v0.19.
    - Update to 2024 rust edition.
    - Add `Node::box_sizing` and `Node::direction` to node wrappers.


## 0.24.0

- Update to bevy v0.18.
    - Add `TextLine::lineheight` field for bevy's `LineHeight` component.
    - Change `SliceRect` fields to `min_inset/max_inset` to match bevy's `BorderRect`.
    - Remove warning for using custom cursor URLs on non-web. Bevy now has its own warning.
    - Remove text shadow group support to reduce maintenance cost. Replace with `AddTextShadow` to match bevy's `TextShadow` for single shadows.


## 0.23.0

- Resume crate maintenance.
- Add `load_local!()` and `local!()` macros for embedding cob files next to the rust files that add UI logic. Hot-reloading embedded files requires bevy v0.20 due to a bug (TODO).
- Remove `sickle_ui_macros` and various unused sickle_ui helpers.


## 0.22.2

- (01/13/2026) Crate maintenance ends.


## 0.22.1

- Fix `CustomCursorUrl`.


## 0.22.0

- Update to `bevy` 0.17.
    - `BorderColor` is no longer a newtype. Use `Splat<BorderColor>(color)` instead.


## 0.21.1

- Fix ordering bug with `DisplayControl` instruction.


## 0.21.0

- Move core COB loading functionality to `bevy_cobweb_ui_core` crate.


## 0.20.1

- Update `bevy_slow_text_outline` to v0.2.0.


## 0.20.0

- Move `TextOutline` to new crate `bevy_slow_text_outline`. `TextOutline` is now re-exported instead of implemented here.


## 0.19.2

- Fix `TextOutline` rendering when antialiasing is enabled.


## 0.19.1

- Bug fixes for `TextOutline`:
    - Apply UI scaling to width instead of offset.
    - Use radial pattern for shadows instead of grid.
    - Apply `TextOutline` antialiasing properly.


## 0.19.0

- Set `TextOutline` default color to black.
- Improve `TextOutline` performance.


## 0.18.0

- Replace `TextOutline::soft_corners` with `TextOutline::anti_aliasing`.


## 0.17.0

- Remove `SetTextShadow` and replace with `TextShadowGroup`.
- Add `TextOutline` instruction as a convenience wrapper around `TextShadowGroup`.


## 0.16.1

- Bug fix for implicit nodes disappearing temporarily when a change on their loadables is hot reloaded.


## 0.16.0

- Fix compile errors in `cobweb_asset_format` sub-crate.


## 0.15.0

- Move `Cob` asset definition to separate `cobweb_asset_format` sub-crate.


## 0.14.4

- Fix file path parsing issue on Windows.


## 0.14.3

- Add `SetTextShadow` loadable for setting the `TextShadow` component.


## 0.14.2

- Bug fix for nodes disappearing temporarily when a change on their loadables is hot reloaded.


## 0.14.1

- Internal optimizations.
- Compile fix for default fonts.


## 0.14.0

- Font improvements
    - Add `firasans` and `firasans_default` features. Disable these if you want to use your own fonts or the default Bevy font. Note that enabling them will add ~4.7MB to binaries, which may not be ideal for web builds.
    - Add `DefaultFont` resource. This is used as the default font for in-crate text instructions like `TextLine`.


## 0.13.4

- Compilation fix for WASM targets. `CustomCursorUrl` is currently broken, see https://github.com/bevyengine/bevy/pull/19006.


## 0.13.3

- Update `TextEditor` to accept `impl Into<Entity>` instead of `Entity`.


## 0.13.2

- Bugfix manifest parsing of `.cobweb` extension.


## 0.13.0

- Update to bevy v0.16.
    - Remove `track_change_detection` feature.
    - Rename `Pressed`/`Released` entity events to `PointerPressed`/`PointerReleased`. Note that now `Pressed`/`Released` are types published by bevy.
    - Add `NodeShadows` loadable.
- Add `treesitter` syntax highlighting (Neovim, etc.).


## 0.12.4

- Bugfix manifest parsing of `.cobweb` extension.


## 0.12.3

- Allow `.cobweb` file extensions in addition to `.cob`.


## 0.12.2

- Only depend on required bevy features instead of default features.
- Add `track_change_detection` feature.


## 0.12.1

- Fix `RepeatedGridVal(Count(1), x)` not being inferred from `GridVals` in COB files for non-builtin variants like `GridVal::MinContent`.


## 0.12.0

### Updates
- Rename:
    - `spawn_scene_and_edit` -> `spawn_scene`
    - `spawn_scene` -> `spawn_scene_simple`
- Automatically add `Interactive` in `RadioButton`.
- Remove `bevy/embedded_watcher` feature from this crate's `hot_reload` feature.
- `TextLineColor` and `TextLineSize` now insert `Text` if it's missing instead of failing.
    - Also `TextLineSize` is no longer a component.


## 0.11.2

### Updates
- Added `PseudoState::custom_static` helper method.
- Add missing `CobwebResult` return type to pseudo-state extension methods.
- Add `enable_if/select_if/check_if/open_if/fold_if` extension methods.


## 0.11.1

### Reverted

- `SceneHandle::get` and `::get_from_root` no longer return a result. They log a warning and return a placeholder entity on failure.


## 0.11.0 (YANKED)

### Highlights
- `SceneHandle` callbacks return `impl CobwebResult`.
- Update `SceneHandle` methods to return `Result<x, SceneHandleError`. This makes the API panic-free.

### Updates
- Update to `bevy_cobweb` 0.16. This comes with better error messages.


## 0.10.0

### Highlights
- Auto-apply `Interactive` when adding interactive callbacks like `.on_pressed`. Users no longer need to add `Interactive` unless they have a custom use for it.

### Updates
- `SceneBuilder` is now a system param instead of resource. `ResMut<SceneBuilder>` -> `SceneBuilder`
- Add `.reactor()` extension method for when `.update_on` is overkill.
- Rename `UpdateId` to `TargetId`.
- Fix scroll widget bug [caused](https://github.com/bevyengine/bevy/pull/16617) by `bevy` 0.15.1.


## 0.9.0

### Highlights
- Rename `load` semantics to `spawn` and `build`.
    - `load_scene` -> `spawn_scene`
    - `load_scene_and_edit` -> `spawn_scene_and_edit`
    - `SceneLoader` -> `SceneBuilder`
    - `LoadedScene` -> `SceneHandle`
- Add `fonts` example.

### Updates
- Add `UiSceneHandle` and `EcsSceneHandle` type aliases to simplify passing `SceneHandle<UiBuilder<Entity>>` and `SceneHandle<EntityCommands>` as function parameters.
- Rename `ControlBuilderExt::edit_child` -> `ControlBuilderExt::edit_control_child`


## 0.8.0

### Hightlights
- Add full support for grid layouts.
    - Added `GridNode` and `AbsoluteGridNode` loadables.
    - Added `fr` builtin type for `GridVal::Fraction`.
    - Added deserialization magic so `RepeatedGridVal` can be obtained from a single `GridVal`. This lets you do `GridNode{ grid_template_rows:[10px 20fr] }` for example.

### Updates
- Rework calculator example to use a COB file with the new grid layout support.
- Implement `Instruction` for `GlobalZIndex`.


## 0.7.0

### Highlights
- Add scene macros to COB files. Scene macros are re-usable scene fragments whose contents can be overridden.
- Add checkbox widget with new `checkbox` example.

### Updates
- Improve deserialization errors for COB loadables.

### Fixes
- Treat carriage returns `\r` as plain whitespace.


## 0.6.0

### Highlights
- Update README to point to the new cobweb ui book!
- Integrate `ReactorResult` from `bevy_cobweb`. All built-in callbacks like `.on_pressed` now let you early-out with `?`, so long as you return `OK` (warns on error) or `DONE` (drops errors).
- Add scroll view widget with new `scroll` example.

### Updates
- Rename `ControlLabel` to `ControlMember`.
- Rename `RadioButtonGroup` to `RadioGroup`.
- Update `ControlRoot` and `ControlMember` to create anonymous labels if an empty string is set for the ID.
- Update `ControlRoot` and `ControlMember` to be structs instead of newtypes. This allows eliding the container when using anonymous ids.
- Remove `Copy` derive from `AnimationSettings`, `AnimationConfig`, and `LoopedAnimationConfig` to avoid silent copies causing issues when editing values.
- Expand API of `NodeAttributes` component to make editing attributes easier.
- Validate loadable names on registration. Only named structs that start uppercase are allowed.
- Simplify `AnimationConfig` and `LoopedAnimationConfig` definitions. Allow the `duration` field to be ignored (e.g. if you only want the delay).
- Add auto-value-extraction for enter animations.
    - Add `AnimatedAttribute::get_value` trait method.
    - Add `Splattable::splat_value` trait method.
    - Rename `Animated::enter_ref` to `Animated::enter_ref_override`. If the override is not set, then `AnimatedAttribute::get_value` will be used to extract the current value for an animation when entering a new state.
- Remove `AnyClone` trait.
- Simplify `FlexNode`/`AbsoluteNode`/`DisplayControl`.
    - These are no longer `ReactComponents`.
    - `DisplayControl` is now a normal component.
    - Removed `WithAbsoluteNode` and `WithFlexNode`.
- Add `SetClipMargin` loadable.
- Re-enable `remove_with_requires` in instruction reversion now that the bevy bug is fixed.
- Update localization example to the COB format.
- Add `.update_text()` extension method for UiBuilder to simplify updating a TextLine with static text.
- Add `Picking` instruction loadable for inserting the `PickingBehavior` component.
- Add `Visibility` component loadable.
- Add hierarchy traversal tools.
- Remove extra lifetime parameter in `LoadedScene`.
- Add `BoxShadow` to `PropagateOpacity`.
- Rename `App` extension method `register_themed` -> `register_static`.
- Rename `DisplayControl::Display` -> `DisplayControl::Show`.
- Improve node cleanup on hot-reloaded removal.
- Remove `id` field from `ControlRoot`. The `responds_to` field in `Responsive` and `Animated` is only for responding to non-root entities in the control group.
- Adjust `PseudoStateParam` API for consistency with other APIs.
- `Enable` and `Disable` entity events now add/remove `FluxInteraction::Disabled`.

### Fixes
- Cursor compile error on WASM.
- `on_pointer_enter` now works properly instead of being an alias for `on_pressed`
- Avoid panicking when accessing UiBuilder if the entity doesn't exist.


## 0.5.1

### Highlights
- Refactor control attributes so they are stored on target entities. You can use the `NodeAttributes` component to add/remove/modify attributes at runtime.

### Updates
- Add `SliderValue::single` and `SliderValue::planar` helpers.
- Rename `AnimatableAttribute` to `AnimatedAttribute`.
- Add derives for setting up animated components and newtype components: `StaticComponent`, `ResponsiveComponent`, `AnimatedComponent`, `StaticReactComponent`, `ResponsiveReactComponent`, `AnimatedReactComponent`, `StaticNewtype`, `ResponsiveNewtype`, `AnimatedNewtype`, `StaticReactNewtype`, `ResponsiveReactNewtype`, `AnimatedReactNewtype`.
- Add `AnyClone` trait that mirrors `Any` but allows cloning the underlying type. Also bounded by `Debug + Send + Sync + 'static` for convenience.

### Fixes
- Internal panic when there is an invalid loadable in a scene node.

## 0.5.0

- `LoadedImageNode::image` is now optional. If no image is specified, a default handle will be inserted.
- Add radio button widget. Use the `RadioButtonGroup` and `RadioButton` loadables to set up radio buttons. See the `radio_buttons` example.
- Remove `#using` section from COB files. All loadable shortnames must be uniquely registered.
- Tighten trait bounds on `Loadable`. It now requires `Reflectable` instead of `Reflect`.
- Fix control group attribute resolution so attributes of the same type (but associated with different pseudo states) won't be layered on top of each other.
- Refactor the `StaticAttribute`/`ResponsiveAttribute`/`AnimatedAttribute` traits so value extraction can be customized.
- Adjust field names of `AnimatedVals` and `AnimationSettings` to match the `Animated` instruction.
- Add `UpdateId` system input type (like `In` or `Trigger`). This is used in `.update()` and `.update_on()` now instead of layered closures.
- Add 'anonymous control groups' which enables using PseudoStates without ControlRoot/ControlLabel if you only need to target one entity.
- Add `NodeShadow` instruction loadable that inserts bevy's `BoxShadow` component. The shadow can be animated.
- Rename `LoadedUiImage`/`UiImageColor`/`UiImageIndex` to `LoadedImageNode`/`ImageNodeColor`/`ImageNodeIndex`.
- Add slider widget. Use the `Slider` and `SliderHandle` loadables to set up a slider. See the `slider` example.
- Update to `bevy` v0.15.0.

## 0.5.0-rc.3

- Replace JSON-based asset format with custom Cobweb Asset Format (COB).
- Many updates and improvements throughout the crate.
- Remove `sickle_ui` dependency. We now vendor a subset of the sickle functionality as subcrates.
- Update to Bevy 0.15.
- Add editor proof of concept.

## 0.4.1

- Automatically add `SickleUiPlugin` and `ReactPlugin` if missing.

## 0.4.0

- Add importing via manifest key to cobweb asset file syntax.
- Move built-in widgets and assets to `builtin` module.
- Add built-in colors mimicking Bevy's color palettes (CSS1 'basic', CSS4 'css', Tailwind CSS 'tailwind').
- Rework widget theming and interactivity to use simpler control scheme. Now you only need `ControlRoot` and `ControlLabel` loadables to set up multi-entity interactive and pseudo-state-sensitive structures.
- Add font families API for accessing fonts.
- Implement `Add` for `SceneFile` and `SceneRef`.
- Add `PropagateOpacity` for controlling opacity of hierarchies. Added `hover_text` example to showcase it.

## 0.3.0

- Update to `bevy_cobweb` v0.11.
- Rename `LoadableFile`/`LoadablePath`/`LoadableRef` to `SceneFile`/`ScenePath`/`SceneRef`.
- Fix bug with hot-reloading scene nodes not taking into account non-loaded sibling entities in the entity hierarchy.
- Optimize importing constants in cobweb asset files.
- Optimize importing specs in cobweb asset files.

## 0.2.0

- Register `DisplayControl` for reflection.
- Refactor `ApplyLoadable` to take `Entity` and `&mut World` instead of `EntityCommands`. This should be a small optimization.
- Split `LoadFonts`, `LoadAudio`, and `LoadImages` into `LoadX`/`LoadLocalizedX` pattern. These asset maps will no longer attempt to load localized assets until the `LocalizationManifest` has negotiated a language list.

## 0.1.1

- Add `JustifyText` and `BreakLineOn` options to `TextLine`.

## 0.1.0

- Initial release.
