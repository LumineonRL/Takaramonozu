//! Orchestrator of one playthrough of one chart with one team.

pub mod activation;
pub mod config;
mod dispatch;
mod effect;
pub mod judgement;
pub mod queue;
pub mod rng;
pub mod tap;

use crate::scalar::Ms;
use crate::song::{EventKind, LANES, Time};
use activation::chain::Chain;
use activation::ladder::Ladder;
use activation::{AMP_LEVELS, AccessorySkill, Payload, Skill, Tally, Triggers, fire};
use config::PlayConfig;
use dispatch::{effects, healing, lasting};
use effect::locks::{Expiry, Tricked};
use effect::{Instant, Lasting};
use judgement::Judgements;
use queue::Queue;
use rng::Rng;
use tap::{JUDGEMENT, UNIT, note_score, overheal_score, overheal_score_checked};

/// `repr(C)` was used during the development process so adding new mechanics didn't reorder the struct and completely
/// break earlier timings with things landing on different cache lines and more mispredictions and all that.
/// I actually really enjoy doing struct size math hold on a second. Except okay there's a lot here this is kind of annoying.
/// I count 2708 bytes with repr(C) and what would be 2704 bytes with repr(Rust).
/// The simulator is effectively feature complete now, though. I can try just removing repr(C) although I doubt it'd do much considering this
/// saves a whooping 4 bytes. But yeah, worth considering now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(C)]
pub struct Scoring {
    pub skills: [Skill; LANES],
    pub accessories: [AccessorySkill; LANES],
    pub team_strength: u32,
    pub trick: u32,
    pub durations: [[Ms; 2]; LANES],
    pub lanes: [u16; LANES],
    /// For Year-Group triggers.
    /// One bit for each lane's character. The bit of the first lane that character is in.
    pub members: [u16; LANES],
    /// HP each lane's card and accessory heal. 0 unless a Healer.
    pub heals: [[u8; 2]; LANES],
    /// Tap bonus per heart
    pub per_heart: u16,
    pub max_hearts: u16,
    pub max_hp: u8,
    pub stats: [u32; LANES],
    /// The lanes an Appeal Boost boosts or a Sync may copy, card then accessory.
    pub targets: [[u16; 2]; LANES],
    /// Appeal Boost's percent, card then accessory.
    pub boosts: [[u16; 2]; LANES],
    /// Card then accessory, at own level + 1..=16 for an Amplify.
    pub amplified: [[[Payload; AMP_LEVELS]; 2]; LANES],
    pub sparks: [u8; LANES],
}

impl Scoring {
    #[must_use]
    pub const fn flat(team_strength: u32) -> Self {
        Self {
            skills: [Skill::NONE; LANES],
            accessories: [AccessorySkill::NONE; LANES],
            team_strength,
            trick: 0,
            durations: [[0; 2]; LANES],
            lanes: [UNIT; LANES],
            members: [0; LANES],
            heals: [[0; 2]; LANES],
            per_heart: 0,
            max_hearts: 0,
            max_hp: 0,
            stats: [0; LANES],
            targets: [[0; 2]; LANES],
            boosts: [[0; 2]; LANES],
            amplified: [[[Payload { value: 0, duration: 0, extra: 0 }; AMP_LEVELS]; 2]; LANES],
            sparks: [0; LANES],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Outcome {
    pub tap: u64,
    pub skill: u64,
    pub notes: u32,
    pub icons: u32,

    /// Not to be confused with the perfect judgement. Hold notes require both
    /// the head and tail or a hold to be perfect, else its a great.
    pub perfects: u32,
    pub activations: u32,
    pub accessory_activations: u32,
}

impl Outcome {
    #[must_use]
    pub const fn score(&self) -> u64 {
        self.tap.saturating_add(self.skill)
    }

    #[inline(always)]
    const fn paid(&self) -> Paid {
        Paid {
            skill: self.skill,
            activations: self.activations,
            accessory_activations: self.accessory_activations,
        }
    }

    #[inline(always)]
    const fn take(&mut self, paid: Paid) {
        self.skill = paid.skill;
        self.activations = paid.activations;
        self.accessory_activations = paid.accessory_activations;
    }
}

#[derive(Clone, Copy)]
struct Paid {
    skill: u64,
    activations: u32,
    accessory_activations: u32,
}

#[must_use]
pub fn run(
    queue: &Queue,
    config: &PlayConfig,
    scoring: &Scoring,
    triggers: &Triggers,
    judgements: &Judgements,
) -> Outcome {
    if triggers.heals() != 0 {
        return healing(queue, config, scoring, triggers, judgements);
    }
    if triggers.lasting() != 0 {
        return lasting::<Expiry, Tricked>(queue, config, scoring, triggers, judgements);
    }
    effects::<Instant>(queue, config, scoring, triggers, judgements)
}

#[expect(clippy::indexing_slicing, reason = "I'll allow it.")]
#[expect(clippy::else_if_without_else, reason = "lazy")]
#[expect(clippy::too_many_lines, reason = "Benchmarked. Splitting it moved what LLVM inlined.")]
#[inline(never)]
fn walk<'q, const STARS: bool, const SCORE: bool, const YEAR: bool, E>(
    queue: &'q Queue,
    config: &PlayConfig,
    scoring: &Scoring,
    triggers: &Triggers,
    judgements: &Judgements,
) -> Outcome
where
    E: Lasting<'q>,
{
    debug_assert_eq!(judgements.records(), queue.events().len(), "judgements of another chart");
    debug_assert_eq!(judgements.seed(), config.seed, "judgements of another trial");

    let offset = config.speed.offset();
    let tricked = scoring.team_strength.saturating_add(scoring.trick);
    let mut out = Outcome::default();
    let mut rng = Rng::new(config.seed, Rng::SKILLS);
    // Pre-allocated slices so LLVM can remove a bounds check.
    // profiling showed bounds checks on each judgement as the hottest part of the code.
    let mut heads = [false; 16];
    let mut lane_bonus = [UNIT; 16];
    lane_bonus[..LANES].copy_from_slice(&scoring.lanes);
    let times = queue.times();
    let n = times.len();
    let events = &queue.events()[..n];
    let combo_notes = &queue.combo_note()[..n];
    let combo_eighths = &queue.combo_eighths()[..n];
    let judged = &judgements.perfect()[..n];
    let (icon_at, icon_lanes) = triggers.icons().columns();
    let (timer_at, timer_lanes) = triggers.time().columns();
    let mut spawns = Spawns::new(queue.icon_times(), icon_at, icon_lanes, offset);
    let mut combo = Tally::new(triggers.combo());
    let mut perfects = Tally::new(triggers.perfects());
    let mut stars = Tally::new(triggers.stars());
    let mut star_perfects = 0_u32;
    let mut expiry = E::new(queue.last_judgement(), queue, scoring);
    if E::PARAM || E::AMP {
        expiry.seed(config.seed);
    }
    if E::FEVER && SCORE {
        expiry.fever_per_note();
    }
    if E::SPARK && SCORE {
        expiry.spark_per_note();
    }
    let mut timer_cursor = 0_usize;
    let mut next_timer = Time(timer_at[0]);
    let mut ladder = Ladder::new(scoring, if SCORE { triggers.score() } else { 0 });
    let mut chain = Chain::new(if YEAR { triggers.year() } else { 0 });

    for tap in 0..n {
        let time = times[tap];

        // Spawns and taps processed before time. Actually unsure if this is how
        // it works in-game, but it is how burrito's sim does it.
        // Duration skills follow the same principle, actually, which gives some
        // credence to that assumption.
        while next_timer.min(expiry.next()) <= time {
            // timer skills really don't roll very often
            core::hint::cold_path();
            let at = next_timer.min(expiry.next());
            if spawns.due < at {
                spawns.drain::<SCORE, YEAR, false, E>(
                    at,
                    offset,
                    scoring,
                    &mut rng,
                    &mut out,
                    &mut ladder,
                    &mut chain,
                    &mut expiry,
                );
            }
            if E::ANY && expiry.next() <= at {
                let paid;
                (rng, paid) = release::<SCORE, YEAR, _>(
                    at,
                    scoring,
                    rng,
                    out,
                    &mut ladder,
                    &mut chain,
                    &mut expiry,
                );
                out.take(paid);
                continue;
            }
            if SCORE {
                ladder.catch_up::<YEAR>(at, scoring, &mut rng, &mut out, &mut chain, &mut expiry);
            }
            moment::<YEAR>(
                timer_lanes[timer_cursor],
                at,
                scoring,
                &mut rng,
                &mut out,
                &mut chain,
                &mut expiry,
            );
            timer_cursor = timer_cursor.saturating_add(1);
            next_timer = Time(timer_at[timer_cursor]);
            if SCORE {
                ladder.settle::<YEAR>(at, scoring, &mut rng, &mut out, &mut chain, &mut expiry);
            }
        }
        if spawns.due < time {
            core::hint::cold_path();
            spawns.drain::<SCORE, YEAR, true, E>(
                time,
                offset,
                scoring,
                &mut rng,
                &mut out,
                &mut ladder,
                &mut chain,
                &mut expiry,
            );
        }

        let event = events[tap];
        let lane = event.lane() as usize;
        if event.is_unscored() {
            if event.kind() == EventKind::End {
                break;
            }
            heads[lane] = judged[tap];
        } else {
            if SCORE {
                ladder.catch_up::<YEAR>(time, scoring, &mut rng, &mut out, &mut chain, &mut expiry);
            }
            let tail = judged[tap];
            let head = (event.kind() == EventKind::Tap) | heads[lane];
            let converted = E::ANY && expiry.converted(time);
            let locked = E::ANY && expiry.locked(time);
            out.tap = out.tap.wrapping_add(if E::TRICKS {
                expiry.total_trick_tap(
                    time,
                    head,
                    tail,
                    if E::HEARTS {
                        u32::from(combo_eighths[tap])
                    } else {
                        combo_notes[tap]
                    },
                    lane_bonus[lane],
                )
            } else if E::HEARTS {
                let strength = if E::PARAM {
                    expiry.param_hearted_strength(locked)
                } else {
                    expiry.heart_strength(locked)
                };
                let judgement =
                    JUDGEMENT[usize::from(locked)][usize::from(head)][usize::from(tail)];
                // I kind of hate this but the scores came out the same and this copy is faster with the check bounds left in. Because I don't know I just run the benchmarks.
                // LLVM works in mysterious ways.
                if STARS || SCORE || YEAR || E::ANY || E::AMP {
                    overheal_score(strength, combo_eighths[tap], lane_bonus[lane], judgement)
                } else {
                    overheal_score_checked(
                        strength,
                        combo_eighths[tap],
                        lane_bonus[lane],
                        judgement,
                    )
                }
            } else {
                note_score(
                    if E::PARAM {
                        expiry.param_strength(locked)
                    } else if locked {
                        tricked
                    } else {
                        scoring.team_strength
                    },
                    combo_notes[tap],
                    lane_bonus[lane],
                    JUDGEMENT[usize::from(locked)][usize::from(head)][usize::from(tail)],
                )
            });
            out.notes = out.notes.wrapping_add(1);
            if E::FEVER && SCORE {
                out.skill = out.skill.saturating_add(expiry.fever_tap(time, out.notes));
            }
            if E::SPARK && SCORE {
                out.skill = out.skill.saturating_add(expiry.spark_tap(time));
            }
            let perfect = converted || (head & tail);
            out.perfects = out.perfects.wrapping_add(u32::from(perfect));
            if E::PSU && SCORE {
                out.skill = out.skill.saturating_add(expiry.psu_tap(perfect));
            }

            // Shoutouts to Snow Maiden Umi. I wonder why they gave a skill to one card and then just never again.
            // I wonder why. Could've been interesting.
            if STARS & event.is_star() & perfect {
                core::hint::cold_path();
                star_perfects = star_perfects.saturating_add(1);
                let due =
                    stars.due(star_perfects) | combo.due(out.notes) | perfects.due(out.perfects);
                hit::<SCORE, YEAR>(
                    due,
                    time,
                    scoring,
                    &mut rng,
                    &mut out,
                    &mut ladder,
                    &mut chain,
                    &mut expiry,
                );
            } else if out.notes == combo.next()
                || out.perfects == perfects.next()
                || (SCORE && out.score() >= ladder.low())
            {
                let due = combo.due(out.notes) | perfects.due(out.perfects);
                hit::<SCORE, YEAR>(
                    due,
                    time,
                    scoring,
                    &mut rng,
                    &mut out,
                    &mut ladder,
                    &mut chain,
                    &mut expiry,
                );
            }
        }
    }

    let last = times.last().copied().unwrap_or_default();
    out.icons = u32::try_from(spawns.spawned(last, offset)).unwrap_or(u32::MAX);
    if E::FEVER && !SCORE {
        out.skill = out.skill.saturating_add(expiry.fever_paid());
    }
    if E::PSU && !SCORE {
        out.skill = out.skill.saturating_add(expiry.psu_paid(out.perfects));
    }
    if E::SPARK && !SCORE {
        out.skill = out.skill.saturating_add(expiry.spark_paid());
    }
    out
}

#[inline(always)]
#[expect(
    clippy::inline_always,
    reason = "I benchmarked and it didn't get inlined with regular inline."
)]
#[expect(
    clippy::too_many_arguments,
    reason = "don't feel like splitting it up. Not even sure if that would affect performance."
)]
fn hit<'q, const SCORE: bool, const YEAR: bool>(
    due: u16,
    now: Time,
    scoring: &Scoring,
    rng: &mut Rng,
    out: &mut Outcome,
    ladder: &mut Ladder,
    chain: &mut Chain,
    expiry: &mut impl Lasting<'q>,
) {
    // tldr here. Score-based scorers can activate once per frame, so this banks
    // their trigger for the next frame after they activate.
    if SCORE && out.score() >= ladder.low() {
        ladder.climb::<YEAR>(due, now, scoring, rng, out, chain, expiry);
    } else {
        moment::<YEAR>(due, now, scoring, rng, out, chain, expiry);
        if SCORE {
            ladder.settle::<YEAR>(now, scoring, rng, out, chain, expiry);
        }
    }
}

/// You can think of this as a millisecond even if that's not quite accurate.
/// Handles the skill activation mask, most skills firing right->left, and then year groups.
#[inline(always)]
fn moment<'q, const YEAR: bool>(
    mask: u16,
    now: Time,
    scoring: &Scoring,
    rng: &mut Rng,
    out: &mut Outcome,
    chain: &mut Chain,
    expiry: &mut impl Lasting<'q>,
) {
    expiry.begin();
    if YEAR {
        let landed = fire::<true, true, _>(mask, now, scoring, rng, out, expiry);
        chain.after(landed, now, scoring, rng, out, expiry);
    } else {
        fire::<false, true, _>(mask, now, scoring, rng, out, expiry);
    }
}

/// Ends a duration effect.
#[inline(never)]
fn release<'q, const SCORE: bool, const YEAR: bool, E>(
    at: Time,
    scoring: &Scoring,
    mut rng: Rng,
    mut out: Outcome,
    ladder: &mut Ladder,
    chain: &mut Chain,
    expiry: &mut E,
) -> (Rng, Paid)
where
    E: Lasting<'q>,
{
    if E::PSU || E::PARAM {
        expiry.expire(at, out.perfects);
        if expiry.next() > at {
            return (rng, out.paid());
        }
    }
    if SCORE {
        ladder.catch_up::<YEAR>(at, scoring, &mut rng, &mut out, chain, expiry);
    }
    let due = expiry.release(at);
    if SCORE {
        ladder.climb::<YEAR>(due, at, scoring, &mut rng, &mut out, chain, expiry);
    } else {
        moment::<YEAR>(due, at, scoring, &mut rng, &mut out, chain, expiry);
    }
    (rng, out.paid())
}

/// For tracking when notes spawn for rhythm icon skill activations so note spawns that
/// won't trigger anything will be ignored.
struct Spawns<'a> {
    icons: &'a [Time],
    at: &'a [u32],
    lanes: &'a [u16],
    cursor: usize,
    due: Time,
}

impl<'a> Spawns<'a> {
    fn new(icons: &'a [Time], at: &'a [u32], lanes: &'a [u16], offset: u32) -> Self {
        let mut spawns = Self { icons, at, lanes, cursor: 0, due: Time(u32::MAX) };
        spawns.due = spawns.firing(offset);
        spawns
    }

    /// Calculates exact timestamp of when the next skill that can be pre-scheduled will
    /// happen.
    #[inline(always)]
    #[expect(clippy::indexing_slicing, reason = "`I should disable this lint.")]
    fn firing(&self, offset: u32) -> Time {
        let count = self.at[self.cursor] as usize;
        self.icons
            .get(count.wrapping_sub(1))
            .map_or(Time(u32::MAX), |t| t.spawn(offset))
    }

    fn spawned(&self, bound: Time, offset: u32) -> usize {
        self.icons.partition_point(|t| t.spawn(offset) < bound)
    }

    #[inline(always)]
    #[expect(clippy::indexing_slicing, reason = "`lanes` is as long as the terminated `at`")]
    #[expect(
        clippy::too_many_arguments,
        reason = "Legit trying to fix this lead to a +7% performance regression. `offset` as a field of `Spawns` moved register allocation to all of `walk`."
    )]
    /// Even though the scheduling->skip logic is only for rhythm icon triggers, the rewrite
    /// here resulting in a MASSIVE (14-53(!!!)%) speedup. It seems to mostly be in branch
    /// prediction logic.
    /// For teams that do have rhythm icon triggers, it doesn't need to check on every spawn
    /// if the skill should activate now. Before if a skill rolled every 20 icons, it would run a check
    /// that came back 19/20 times which was A) slow and B) hard to predict. Now that's gone.
    /// For teams that don't have rhythm icon triggers, `due` will always be greater than `time`, so
    /// there's no branch predicting to do whatsoever.
    fn drain<'q, const SCORE: bool, const YEAR: bool, const LAST: bool, E>(
        &mut self,
        bound: Time,
        offset: u32,
        scoring: &Scoring,
        rng: &mut Rng,
        out: &mut Outcome,
        ladder: &mut Ladder,
        chain: &mut Chain,
        expiry: &mut E,
    ) where
        E: Lasting<'q>,
    {
        let mut stop = bound;
        loop {
            while self.due < stop {
                let now = self.due;
                if SCORE {
                    ladder.catch_up::<YEAR>(now, scoring, rng, out, chain, expiry);
                }
                moment::<YEAR>(self.lanes[self.cursor], now, scoring, rng, out, chain, expiry);
                self.cursor = self.cursor.saturating_add(1);
                self.due = self.firing(offset);
                if SCORE {
                    ladder.settle::<YEAR>(now, scoring, rng, out, chain, expiry);
                }
                if E::ANY {
                    stop = stop.min(expiry.next());
                }
                while LAST && E::ANY && expiry.next() == bound && self.due >= bound {
                    let paid;
                    (*rng, paid) = release::<SCORE, YEAR, _>(
                        bound,
                        scoring,
                        rng.clone(),
                        *out,
                        ladder,
                        chain,
                        expiry,
                    );
                    out.take(paid);
                }
            }
            if !E::ANY || stop == bound {
                return;
            }
            core::hint::cold_path();
            let paid;
            (*rng, paid) =
                release::<SCORE, YEAR, _>(stop, scoring, rng.clone(), *out, ladder, chain, expiry);
            out.take(paid);
            stop = bound.min(expiry.next());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AccessorySkill, Outcome, Scoring, Skill, Triggers, run};
    use crate::play::config::{NoteSpeed, PlayConfig};
    use crate::play::judgement::Judgements;
    use crate::play::queue::Queue;
    use crate::scalar::{RATE_UNIT, Rate};
    use crate::skill::{SkillEffect, TriggerType};
    use crate::song::{
        Chart, ChartArena, ChartIdx, ChartRows, Difficulty, Event, EventKind, SongIdx, Time,
    };

    /// Fake skill that always procs so they can be tested.
    pub(super) const ALWAYS: Rate = RATE_UNIT;

    pub(super) fn arena(judgements: &[(Time, Event)]) -> ChartArena {
        let mut arena = ChartArena::default();
        arena.push(SongIdx(0), Difficulty::Master, judgements);
        arena
    }

    pub(super) fn only(arena: &ChartArena) -> Chart {
        *arena.chart(ChartIdx(0)).expect("the one chart just pushed")
    }

    pub(super) fn tap(ms: u32, lane: u8) -> (Time, Event) {
        (Time(ms), Event::new(lane, EventKind::Tap, false, false))
    }

    pub(super) fn config() -> PlayConfig {
        PlayConfig::new(NoteSpeed::FASTEST, PlayConfig::ALL_PERFECT, 0)
    }

    pub(super) fn sloppy(accuracy: Rate, seed: u64) -> PlayConfig {
        PlayConfig { accuracy, seed, ..config() }
    }

    pub(super) fn scorer(threshold: u16, chance: Rate, value: u32) -> Skill {
        Skill {
            value,
            chance,
            threshold,
            effect: SkillEffect::Scorer,
            trigger: TriggerType::RhythmIcons,
            limit: None,
        }
    }

    pub(super) fn worn(chance: Rate, value: u32) -> AccessorySkill {
        AccessorySkill { value, chance, effect: SkillEffect::Scorer }
    }

    pub(super) fn play(queue: &Queue, scoring: &Scoring) -> Outcome {
        seeded(queue, scoring, 0)
    }

    pub(super) fn seeded(queue: &Queue, scoring: &Scoring, seed: u64) -> Outcome {
        at(queue, scoring, &PlayConfig { seed, ..config() })
    }

    pub(super) fn at(queue: &Queue, scoring: &Scoring, config: &PlayConfig) -> Outcome {
        let triggers = Triggers::build(queue, scoring);
        let judgements = Judgements::build(queue, config);
        run(queue, config, scoring, &triggers, &judgements)
    }

    #[expect(
        clippy::arithmetic_side_effects,
        reason = "why can't you configure clippy.toml to disable this in tests?"
    )]
    pub(super) fn fifty_one() -> ChartArena {
        let stream: Vec<_> = (0..51).map(|i| tap(2000 + i * 100, (i % 9) as u8)).collect();
        arena(&stream)
    }

    #[test]
    fn check_hold_note_start() {
        let stream = [
            (Time(2000), Event::new(0, EventKind::HoldStart, false, false)),
            tap(4000, 1),
            (Time(9000), Event::new(0, EventKind::HoldRelease, false, false)),
        ];
        let arena = arena(&stream);
        let queue = Queue::build(&arena, &only(&arena)).expect("terminated");
        assert_eq!(queue.icons(), 2, "one for the hold, one for the tap");
        assert_eq!(queue.icons(), queue.notes(), "same count");

        let mut scoring = Scoring::flat(0);
        scoring.skills[3] = scorer(1, ALWAYS, 7);
        let out = play(&queue, &scoring);
        assert_eq!(out.activations, 2);
        assert_eq!(out.skill, 14);

        let slow = PlayConfig::new(NoteSpeed::SLOWEST, PlayConfig::ALL_PERFECT, 0);
        assert_eq!(at(&queue, &scoring, &slow).icons, 2);
    }

    #[test]
    fn check_simultaneous_note_spawns() {
        let stream = [tap(1400, 0), tap(2000, 1)];
        let arena = arena(&stream);
        let queue = Queue::build(&arena, &only(&arena)).expect("terminated");
        assert_eq!(queue.times()[1].spawn(NoteSpeed::FASTEST.offset()), queue.times()[0]);

        let mut scoring = Scoring::flat(0);
        scoring.skills[0] = scorer(1, ALWAYS, 5);
        let out = play(&queue, &scoring);
        assert_eq!(out.icons, 2);
        assert_eq!(out.activations, 2);
    }
}
