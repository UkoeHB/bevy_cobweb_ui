use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use cob_sickle_math::Lerp;

use crate::*;

pub struct UiStyle<'a>
{
    pub commands: EntityCommands<'a>,
}

impl UiStyle<'_>
{
    /// Returns the Entity that is the target of all styling commands
    pub fn id(&self) -> Entity
    {
        self.commands.id()
    }

    /// Returns the underlying EntityCommands via reborrow
    pub fn entity_commands(&mut self) -> EntityCommands<'_>
    {
        self.commands.reborrow()
    }
}

pub trait UiStyleExt
{
    /// Styling commands for UI Nodes
    ///
    /// `sickle_ui` exposes functions for all standard bevy styleable attributes.
    /// Manual extension can be done for custom styling needs via extension traits:
    ///
    /// ```rust
    /// pub trait SetMyPropExt {
    ///     fn my_prop(&mut self, value: f32) -> &mut Self;
    /// }
    ///
    /// impl SetMyPropExt for UiStyle<'_> {
    ///     fn my_prop(&mut self, value: f32) -> &mut Self {
    ///         // SetMyProp is assumed to be an EntityCommand
    ///         // Alternatively a closure can be supplied as per a standard bevy command
    ///         // NOTE: All built-in commands structs are public and can be re-used in extensions
    ///         self.entity_commands().add(SetMyProp {
    ///             value
    ///         });
    ///         self
    ///     }
    /// }
    /// ```
    fn style(&mut self, entity: Entity) -> UiStyle<'_>;
}

impl UiStyleExt for Commands<'_, '_>
{
    fn style(&mut self, entity: Entity) -> UiStyle<'_>
    {
        UiStyle { commands: self.entity(entity) }
    }
}

pub struct UiStyleUnchecked<'a>
{
    pub commands: EntityCommands<'a>,
}

impl UiStyleUnchecked<'_>
{
    /// Returns the Entity that is the target of all styling commands
    pub fn id(&self) -> Entity
    {
        self.commands.id()
    }

    /// Returns the underlying EntityCommands via reborrow
    pub fn entity_commands(&mut self) -> EntityCommands<'_>
    {
        self.commands.reborrow()
    }
}

pub trait UiStyleUncheckedExt
{
    /// Same as [`UiStyleExt::style`], except styling calls will bypass attribute locks
    fn style_unchecked(&mut self, entity: Entity) -> UiStyleUnchecked<'_>;
}

impl UiStyleUncheckedExt for Commands<'_, '_>
{
    fn style_unchecked(&mut self, entity: Entity) -> UiStyleUnchecked<'_>
    {
        UiStyleUnchecked { commands: self.entity(entity) }
    }
}

pub trait LogicalEq<Rhs: ?Sized = Self>
{
    fn logical_eq(&self, other: &Rhs) -> bool;

    fn logical_ne(&self, other: &Rhs) -> bool
    {
        !self.logical_eq(other)
    }
}

/// Dummy stylable attribute used for tracking state changes
///
/// This can be used in animated themes to provide discretized states to interop with logic
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Reflect)]
pub enum TrackedStyleState
{
    #[default]
    None,
    Transitioning,
    Enter,
    Idle,
    Hover,
    Pressed,
    Released,
    Canceled,
}

impl Lerp for TrackedStyleState
{
    fn lerp(&self, to: Self, t: f32) -> Self
    {
        if t == 0. {
            *self
        } else if t == 1. {
            to
        } else {
            Self::Transitioning
        }
    }
}

impl TrackedStyleState
{
    pub fn default_vals() -> AnimatedVals<Self>
    {
        AnimatedVals {
            enter_ref: Self::Enter.into(),
            idle: Self::Idle,
            hover: Self::Hover.into(),
            press: Self::Pressed.into(),
            cancel: Self::Canceled.into(),
            ..default()
        }
    }
}
