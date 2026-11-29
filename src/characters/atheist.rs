use crate::ability;
use crate::character;
use crate::ctx;
use crate::event;
use crate::game;
use crate::player;
use crate::setup;

pub struct Def;

impl character::Def for Def {
    fn id(&self) -> &'static str {
        "atheist"
    }

    fn name(&self) -> &'static str {
        "Atheist"
    }

    fn kind(&self) -> character::Kind {
        character::Kind::Townsfolk
    }

    /// The Storyteller can break the game rules: with no demon, they may kill
    /// a player each night* so the town cannot tell (at the Imp's turn).
    fn night_order(&self) -> character::NightOrder {
        character::NightOrder {
            first: None,
            other: Some(24),
        }
    }

    fn night_action(&self) -> Option<character::NightAction> {
        Some(character::NightAction::ReadWrite(act))
    }

    /// "Even if you are dead": the storyteller's kills go on after the
    /// Atheist dies, but only in a demonless game (not for a Drunk who
    /// believes they are the Atheist).
    fn wakes_tonight(&self, state: &game::State, _me: &player::Id) -> bool {
        state.demonless()
    }

    /// [No evil characters]: the Minion and Demon slots become Townsfolk.
    fn setup_counts(&self, counts: setup::Counts) -> Vec<setup::Counts> {
        let evil = counts.minions + counts.demons;
        vec![
            counts
                .with(character::Kind::Minion, 0)
                .with(character::Kind::Demon, 0)
                .with(character::Kind::Townsfolk, counts.townsfolk + evil),
        ]
    }

    /// There is no Demon to kill: good wins by executing the Storyteller.
    fn demonless(&self) -> bool {
        true
    }

    /// The town may nominate and execute the Storyteller.
    fn storyteller_nominable(&self) -> bool {
        true
    }

    /// Good wins if an Atheist is in play; otherwise (a Drunk who believes
    /// they are the Atheist, or a bluff) evil wins.
    fn on_storyteller_executed(&self, ctx: &mut ctx::Write<'_>) {
        let winner = if ctx.state().demonless() {
            character::Alignment::Good
        } else {
            character::Alignment::Evil
        };
        ctx.win(winner);
    }
}

/// Each night* the storyteller may kill a player (nobody wakes); the town
/// learns only who died at dawn.
fn act(ctx: &mut ctx::Write<'_>, me: &player::Id, _night: u32) {
    let mut read = ctx.read();
    if !ability::storyteller_agrees(&mut read, me, &Def, "does a player die tonight?") {
        return;
    }
    let candidates = read.state().alive_ids();
    let question = "who dies tonight?";
    if let Some(target) = ability::storyteller_picks_player(&mut read, me, &Def, question, candidates)
    {
        ctx.kill(&target, event::Cause::Ability { by: me.clone() });
    }
}
