use bevy::ecs::system::EntityCommands;
use bevy::prelude::EntityWorldMut;

use crate::*;

pub trait ManageFluxInteractionStopwatchLockExt
{
    /// Set the [`FluxInteractionStopwatchLock`] of the entity to the given duration
    ///
    /// This in turn will keep the [`crate::flux_interaction::FluxInteractionStopwatch`] for the given period.
    fn lock_stopwatch(&mut self, owner: &'static str, duration: StopwatchLock) -> &mut Self;

    /// Release the [`FluxInteractionStopwatchLock`] of the entity
    ///
    /// The [`crate::flux_interaction::FluxInteractionStopwatch`] will cleaned up normally
    fn try_release_stopwatch_lock(&mut self, lock_of: &'static str) -> &mut Self;
}

impl ManageFluxInteractionStopwatchLockExt for EntityCommands<'_>
{
    fn lock_stopwatch(&mut self, owner: &'static str, duration: StopwatchLock) -> &mut Self
    {
        self.queue(move |mut emut: EntityWorldMut| {
            if let Some(mut lock) = emut.get_mut::<FluxInteractionStopwatchLock>() {
                lock.lock(owner, duration);
            } else {
                let mut lock = FluxInteractionStopwatchLock::new();
                lock.lock(owner, duration);
                emut.insert(lock);
            }
        });
        self
    }

    fn try_release_stopwatch_lock(&mut self, lock_of: &'static str) -> &mut Self
    {
        self.queue(move |mut emut: EntityWorldMut| {
            if let Some(mut lock) = emut.get_mut::<FluxInteractionStopwatchLock>() {
                lock.release(lock_of);
            }
        });
        self
    }
}

pub trait ManagePseudoStateExt
{
    /// Add a [`PseudoState`] to the entity if it doesn't have it already
    ///
    /// Will insert the carrier [`PseudoStates`] component if necessary.
    /// Will not trigger change detection if the state is already in the collection.
    fn add_pseudo_state(&mut self, state: PseudoState) -> &mut Self;

    /// Removes a [`PseudoState`] from the entity
    ///
    /// Does not remove the [`PseudoStates`] even if it is empty as a result of the removal.
    fn remove_pseudo_state(&mut self, state: PseudoState) -> &mut Self;
}

impl ManagePseudoStateExt for EntityCommands<'_>
{
    fn add_pseudo_state(&mut self, state: PseudoState) -> &mut Self
    {
        self.queue(move |mut emut: EntityWorldMut| {
            emut.add_pseudo_state(state);
        });
        self
    }

    fn remove_pseudo_state(&mut self, state: PseudoState) -> &mut Self
    {
        self.queue(move |mut emut: EntityWorldMut| {
            emut.remove_pseudo_state(state);
        });

        self
    }
}

impl ManagePseudoStateExt for EntityWorldMut<'_>
{
    fn add_pseudo_state(&mut self, state: PseudoState) -> &mut Self
    {
        let entity = self.id();

        self.world_scope(move |world| {
            let pseudo_states = world.get_mut::<PseudoStates>(entity);

            if let Some(mut pseudo_states) = pseudo_states {
                // NOTE: we must check here, as calling the add fn will trigger change detection
                if !pseudo_states.has(&state) {
                    pseudo_states.add(state);
                }
            } else {
                let mut pseudo_states = PseudoStates::new();
                pseudo_states.add(state);

                world.entity_mut(entity).insert(pseudo_states);
            }
        });

        self
    }

    fn remove_pseudo_state(&mut self, state: PseudoState) -> &mut Self
    {
        let entity = self.id();

        self.world_scope(move |world| {
            let Some(mut pseudo_states) = world.get_mut::<PseudoStates>(entity) else {
                return;
            };

            // NOTE: we must check here, as calling the remove fn will trigger change detection
            if pseudo_states.has(&state) {
                pseudo_states.remove(state);
            }
        });

        self
    }
}
