use std::rc::Rc;

use anyhow::Result;
use rustlings::{
    audio::{
        EFFECT_BUILDER_WARNING, EFFECT_DOWN, EFFECT_ENTER_EXIT, EFFECT_EXPLODE, EFFECT_FRY,
        EFFECT_LETS_GO, EFFECT_OHNO, EFFECT_OPEN_ENTRANCES, EFFECT_SPLAT, EFFECT_STEEL,
    },
    game_data::{
        Bitmap, GameData, LEVEL_HEIGHT, Level, NUM_PARTICLE_SETS, Skill, Sprite,
        file::{ground::InteractionType, main::MaskSprite},
    },
};

use crate::{
    geometry::Rect,
    scenes::{
        common::{BRICK_COLOR, BRICK_LINE_WIDTH, DIG_LINE_WIDTH, TerrainDiff, TerrainDiffKind},
        scene_level::audio_event::AudioEvent,
    },
    state::{
        Activity, ActivityStateBuilding, ActivityStateDigging, ActivityStateFalling, BlockField,
        Direction, LemmingAnimation, LemmingHealth, LemmingState, ObjectState, SceneStateLevel,
        TerrainProps,
    },
};

#[derive(PartialEq, Clone, Copy)]
enum AnimationType {
    Triggered,
    Loop,
    Static,
}

struct Object {
    animation_type: AnimationType,
    interaction_type: InteractionType,
    animation_start: usize,
    last_frame: usize,
    trap_sound_effect: u8,
    x: u32,
    y: u32,
}

pub struct Simulation {
    objects: Vec<Object>,
    entrances: Vec<usize>,
    released_total: u32,
    terrain_diff: Vec<TerrainDiff>,
    game_data: Rc<GameData>,
}

#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub enum SelectionResult {
    Abort,
    Fallback,
    Success,
    Steel,
}

#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(Debug))]
enum LemmingVerdict {
    Continue,
    Death,
    Exit,
}

#[derive(PartialEq)]
enum CanBashDecision {
    Ok,
    Steel,
    OneWay,
}

const TERRAIN_DIFF_CAPACITY: usize = 99;

const TICK_FX_LETS_GO: u64 = 16;
const TICK_FX_OPEN_ENTRANCES: u64 = 35;
const TICK_OPEN_ENTRANCES: u64 = 36;
const TICK_START_SPAWN: u64 = 46;
const TICK_START_TUNE: u64 = 56;

const SPAWN_COUNTDOWN_DEFAULT: u32 = 10;
const SPAWN_X: u32 = 24;
const SPAWN_Y: u32 = 14;

const MAX_SAFE_FALL: u32 = 60;
const FALL_DISTANCE_PER_FRAME: u32 = 3;
const FALL_DISTANCE_START_OFFSET: u32 = 3;
const FALL_DISTANCE_FLOAT: u32 = 16;

const MAX_STEP_UP: u32 = 2;
const MAX_JUMP: u32 = 6;
const MAX_STEP_DOWN: u32 = 3;
const JUMP_DISTANCE: u32 = 2;

const DIG_X_OFFSET: i32 = -4;

const MAX_BASH_DOWN: u32 = 2;
const BASH_CHECK_DISTANCE: u32 = 4;

const MIN_HEAD_Y: i32 = -5;
const CEILING_HIT_HEAD_RESET: i32 = MIN_HEAD_Y - 2;

const DROWNER_MIN_WALL_DISTANCE: u32 = 8;

const BUILDER_BRICK_COUNT: u32 = 12;

pub const EXPLODE_COUNTDOWN_TICKS: u32 = 79;

impl Simulation {
    pub fn new(game_data: Rc<GameData>, level: &Level) -> Result<Self> {
        let objects = level
            .objects
            .iter()
            .map(|o| -> Result<Object> {
                let info = game_data.resolve_object(o.id as usize, level.graphics_set as usize)?;

                let animation_type = if info.animation_end == 1 {
                    AnimationType::Static
                } else if info.animation_loops {
                    AnimationType::Loop
                } else {
                    AnimationType::Triggered
                };

                Ok(Object {
                    animation_type,
                    interaction_type: info.interaction_type,
                    animation_start: info.animation_start,
                    last_frame: info.animation_end.saturating_sub(1),
                    trap_sound_effect: info.trap_sound_effect as u8,
                    x: o.x as u32,
                    y: o.y as u32,
                })
            })
            .collect::<Result<Vec<Object>>>()?;

        let entrances: Vec<usize> = objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.interaction_type == InteractionType::Entrance)
            .map(|(i, _)| i)
            .collect();

        Ok(Self {
            objects,
            entrances,
            released_total: level.parameters.released,
            terrain_diff: Vec::with_capacity(TERRAIN_DIFF_CAPACITY),
            game_data: Rc::clone(&game_data),
        })
    }

    pub fn initialize(&self, state: &mut SceneStateLevel) {
        for (i, object) in self.objects.iter().enumerate() {
            let object_state = &mut state.object_state[i];

            object_state.triggered = false;
            object_state.frame = if object.interaction_type == InteractionType::Entrance {
                object.animation_start
            } else {
                0
            };
        }
    }

    pub fn tick(&mut self, state: &mut SceneStateLevel, audio_event: &mut AudioEvent) {
        let current_tick = state.tick;
        state.tick += 1;

        match current_tick {
            TICK_FX_LETS_GO => audio_event.play_fx(EFFECT_LETS_GO),
            TICK_FX_OPEN_ENTRANCES => audio_event.play_fx(EFFECT_OPEN_ENTRANCES),
            TICK_OPEN_ENTRANCES => {
                self.open_entrances(state);
            }
            TICK_START_SPAWN => state.spawn_countdown = Some(SPAWN_COUNTDOWN_DEFAULT),
            TICK_START_TUNE => audio_event.start_tune(),
            _ => (),
        }

        if state.armageddon.is_none() {
            self.tick_spawn(state);
        }

        self.tick_armageddon(state);
        self.tick_lemmings(state, audio_event);
        self.tick_objects(state);
    }

    pub fn assign_skill(
        &mut self,
        state: &mut SceneStateLevel,
        index: usize,
        skill: Skill,
    ) -> SelectionResult {
        let mut terrain = Terrain::new(
            &mut state.terrain,
            &mut state.terrain_map,
            &mut self.terrain_diff,
            &self.game_data.mask_sprites,
        );

        state.lemmings[index].assign_skill(&mut terrain, skill)
    }

    pub fn get_diff(&self) -> &[TerrainDiff] {
        &self.terrain_diff
    }

    pub fn clear_diff(&mut self) {
        self.terrain_diff.clear();
    }

    fn open_entrances(&self, state: &mut SceneStateLevel) {
        for (i, object) in self.objects.iter().enumerate() {
            if object.interaction_type != InteractionType::Entrance {
                continue;
            }

            let object_state = &mut state.object_state[i];

            object_state.triggered = true;
            object_state.frame = object.animation_start;
        }
    }

    fn tick_armageddon(&mut self, state: &mut SceneStateLevel) {
        let Some(armageddon) = &mut state.armageddon else {
            return;
        };

        if !armageddon.nuking {
            return;
        }

        let Some(victim) = state.lemmings.iter_mut().find(|l| !l.armageddon) else {
            armageddon.nuking = false;
            return;
        };

        victim.armageddon = true;

        if victim.countdown.is_none()
            && !matches!(victim.activity, Activity::Splatting | Activity::Frying)
        {
            victim.countdown = Some(EXPLODE_COUNTDOWN_TICKS);
        }
    }

    fn tick_lemmings(&mut self, state: &mut SceneStateLevel, audio_event: &mut AudioEvent) {
        let mut terrain = Terrain::new(
            &mut state.terrain,
            &mut state.terrain_map,
            &mut self.terrain_diff,
            &self.game_data.mask_sprites,
        );
        let mut lemmings_rescued: u32 = 0;

        state.lemmings.retain_mut(|lemming| {
            let verdict = lemming.tick(
                &mut terrain,
                &mut state.object_state,
                &self.objects,
                audio_event,
            );

            if verdict == LemmingVerdict::Exit {
                lemmings_rescued += 1;
            }

            verdict == LemmingVerdict::Continue
        });

        state.lemmings_in += lemmings_rescued;
    }

    fn tick_spawn(&self, state: &mut SceneStateLevel) {
        let Some(spawn_countdown) = &mut state.spawn_countdown else {
            return;
        };

        const PATTERNS: [[usize; 4]; 4] = [[0, 0, 0, 0], [0, 1, 1, 0], [0, 1, 2, 1], [0, 1, 2, 3]];

        *spawn_countdown = spawn_countdown.saturating_sub(1);
        if *spawn_countdown > 0 {
            return;
        }

        let entrance_index =
            PATTERNS[(self.entrances.len() - 1) % 4][state.lemmings_out as usize % 4];
        let entrance = &self.objects[self.entrances[entrance_index]];

        let mut lemming = LemmingState {
            id: state.lemmings_out,
            x: (entrance.x + SPAWN_X) as i32,
            y: (entrance.y + SPAWN_Y) as i32,
            ..Default::default()
        };

        lemming.transition_to(Activity::Falling(Default::default()));

        state.lemmings.push_back(lemming);
        state.lemmings_out += 1;

        if state.lemmings_out == self.released_total {
            state.spawn_countdown = None;
        } else {
            state.spawn_countdown = Some(99_u32.saturating_sub(state.release_rate) / 2 + 4);
        }
    }

    fn tick_objects(&self, state: &mut SceneStateLevel) {
        for (i, object) in self.objects.iter().enumerate() {
            let object_state = &mut state.object_state[i];

            if object.animation_type == AnimationType::Loop
                || (object.animation_type == AnimationType::Triggered && object_state.triggered)
            {
                object_state.frame += 1;
                if object_state.frame > object.last_frame {
                    object_state.frame = 0;
                    object_state.triggered = false;
                }
            }
        }
    }
}

impl LemmingState {
    fn tick(
        &mut self,
        terrain: &mut Terrain,
        object_state: &mut [ObjectState],
        objects: &[Object],
        audio_event: &mut AudioEvent,
    ) -> LemmingVerdict {
        self.ignore_blocker = false;

        let countdown_tripped = self.tick_countdown(audio_event);

        let mut verdict = if !countdown_tripped {
            match self.health {
                LemmingHealth::Healthy => match &self.activity {
                    Activity::Falling(_) => self.tick_faller(terrain, audio_event),
                    Activity::Walking => self.tick_walker(terrain),
                    Activity::Climbing => self.tick_climber(terrain),
                    Activity::Hoisting => self.tick_hoister(),
                    Activity::Digging(_) => self.tick_digger(terrain, audio_event),
                    Activity::Bashing => self.tick_basher(terrain, audio_event),
                    Activity::Mining => self.tick_miner(terrain, audio_event),
                    Activity::Blocking => self.tick_blocker(terrain),
                    Activity::Building(_) => self.tick_builder(terrain, audio_event),
                    Activity::Shrugging => self.tick_shrugger(),
                    Activity::Splatting | Activity::Frying => self.tick_death(),
                    Activity::Jumping => self.tick_jumper(terrain),
                    Activity::Drowning => self.tick_drowner(terrain),
                    Activity::Floating(_) => self.tick_floater(terrain),
                    Activity::Exiting => self.tick_exiting(),
                },
                LemmingHealth::OhNo => self.tick_ohno(terrain, audio_event),
                LemmingHealth::Exploding => self.tick_exploding(terrain),
            }
        } else {
            LemmingVerdict::Continue
        };

        if !self.ignore_blocker {
            self.turn_if_blocked(terrain);
        }

        if let Some(animation) = self.animation
            && verdict != LemmingVerdict::Death
            && (self.y >= (LEVEL_HEIGHT + animation.foot().1) as i32
                || !self.process_environment(terrain, object_state, objects, audio_event))
        {
            verdict = LemmingVerdict::Death;
        }

        if verdict == LemmingVerdict::Death && matches!(self.activity, Activity::Blocking) {
            terrain.clear_block_field(self.x, self.y);
        }

        verdict
    }

    fn tick_countdown(&mut self, audio_event: &mut AudioEvent) -> bool {
        let Some(countdown) = &mut self.countdown else {
            return false;
        };

        if *countdown > 0 {
            *countdown -= 1;
            false
        } else {
            self.countdown = None;

            self.set_health(
                match self.activity {
                    Activity::Falling(_)
                    | Activity::Floating(_)
                    | Activity::Drowning
                    | Activity::Frying => LemmingHealth::Exploding,
                    _ => LemmingHealth::OhNo,
                },
                audio_event,
            );

            true
        }
    }

    fn set_health(&mut self, health: LemmingHealth, audio_event: &mut AudioEvent) {
        if health == self.health {
            return;
        }

        match health {
            LemmingHealth::Exploding => {
                audio_event.play_fx(EFFECT_EXPLODE);
                self.animation = Some(LemmingAnimation::Explosion);
            }
            LemmingHealth::OhNo => {
                audio_event.play_fx(EFFECT_OHNO);
                self.animation = Some(LemmingAnimation::OhNo);
            }
            _ => (),
        }

        self.frame = 0;
        self.health = health;
    }

    fn turn_if_blocked(&mut self, terrain: &Terrain) {
        let block_field = terrain
            .terrain_at(self.x, self.y)
            .unwrap_or_default()
            .block_field();

        match (block_field, self.direction) {
            (BlockField::Left, Direction::Right) => self.direction = Direction::Left,
            (BlockField::Right, Direction::Left) => self.direction = Direction::Right,
            _ => (),
        }
    }

    fn assign_skill(&mut self, terrain: &mut Terrain, skill: Skill) -> SelectionResult {
        if !self.supports_skill_tier1(terrain, skill) {
            return SelectionResult::Abort;
        }

        if !self.supports_skill_tier2(skill) {
            return skill_fallback_mode(skill);
        }

        let selection_decision_tier3 = self.supports_skill_tier3(skill, terrain);
        if selection_decision_tier3 != SelectionResult::Success {
            return selection_decision_tier3;
        }

        self.assign_skill_unchecked(terrain, skill);

        SelectionResult::Success
    }

    fn process_environment(
        &mut self,
        terrain: &Terrain,
        object_state: &mut [ObjectState],
        objects: &[Object],
        audio_event: &mut AudioEvent,
    ) -> bool {
        let Some(terrain) = terrain.terrain_at(self.x, self.y) else {
            return true;
        };

        let mut keep = true;

        if terrain.trap() {
            let object_index = terrain.object_index() as usize;
            let object_state = &mut object_state[object_index];

            if !object_state.triggered {
                object_state.triggered = true;
                keep = false;

                audio_event.play_fx(objects[object_index].trap_sound_effect);
            }
        }

        if terrain.disintegrate() {
            if !matches!(self.activity, Activity::Frying) {
                audio_event.play_fx(EFFECT_FRY);
            }

            self.transition_to(Activity::Frying);
        }

        if terrain.drown() {
            if !matches!(self.activity, Activity::Drowning) {
                audio_event.play_fx(EFFECT_DOWN);
            }

            self.transition_to(Activity::Drowning);
        }

        if terrain.exit() && !matches!(self.activity, Activity::Falling(_) | Activity::Exiting) {
            audio_event.play_fx(EFFECT_ENTER_EXIT);
            self.transition_to(Activity::Exiting);
        }

        keep
    }

    fn transition_to(&mut self, activity: Activity) {
        if self.activity == activity {
            return;
        }

        self.frame = match activity {
            Activity::Digging(_) => activity.default_animation().frame_count() - 1,
            Activity::Mining => {
                self.y += 1;
                0
            }
            _ => 0,
        };

        self.animation = Some(activity.default_animation());
        self.activity = activity;
    }

    fn tick_faller(&mut self, terrain: &Terrain, audio_event: &mut AudioEvent) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        let mut transition_to: Option<Activity> = None;

        let Activity::Falling(state) = &mut self.activity else {
            unreachable!();
        };

        let dy = terrain.delta_y_descend(self.x, self.y, FALL_DISTANCE_PER_FRAME);

        if dy < FALL_DISTANCE_PER_FRAME {
            self.y += dy as i32;

            transition_to = Some(if state.delta_y <= MAX_SAFE_FALL {
                Activity::Walking
            } else {
                Activity::Splatting
            });
        } else if self.floater && state.delta_y >= FALL_DISTANCE_FLOAT {
            self.transition_to(Activity::Floating(Default::default()));
        } else {
            self.y += FALL_DISTANCE_PER_FRAME as i32;
            state.delta_y += FALL_DISTANCE_PER_FRAME;
        }

        if let Some(activity) = transition_to {
            if activity == Activity::Splatting {
                audio_event.play_fx(EFFECT_SPLAT);
            }

            self.transition_to(activity);
        }

        LemmingVerdict::Continue
    }

    fn tick_floater(&mut self, terrain: &Terrain) -> LemmingVerdict {
        const FRAME_PATTERN: &[usize] = &[1, 2, 3, 3, 2, 1, 0, 0];
        let mut transition_to: Option<Activity> = None;

        let Activity::Floating(state) = &mut self.activity else {
            unreachable!();
        };

        let descent: i32 = match state.tick {
            0..=2 => {
                self.frame += 1;
                3
            }
            3 => {
                self.animation = Some(LemmingAnimation::Umbrella);
                self.frame = 1;
                3
            }
            4 => -1,
            5 => 0,
            6 | 7 => 1,
            _ => {
                self.frame = FRAME_PATTERN[(state.tick - 8) as usize % FRAME_PATTERN.len()];
                2
            }
        };

        state.tick += 1;

        let dy = terrain.delta_y_descend(self.x, self.y, 4) as i32;

        if dy <= descent {
            self.y += dy;

            transition_to = Some(Activity::Walking);
        } else {
            self.y += descent;
        }

        if let Some(activity) = transition_to {
            self.transition_to(activity);
        }

        LemmingVerdict::Continue
    }

    fn tick_jumper(&mut self, terrain: &Terrain) -> LemmingVerdict {
        let old_y = self.y;
        let dy = terrain.delta_y_ascend(self.x, self.y - 1, JUMP_DISTANCE + 1);

        if dy < JUMP_DISTANCE {
            self.y -= dy as i32;
            self.transition_to(Activity::Walking);
        } else {
            self.y -= JUMP_DISTANCE as i32;
        }

        if old_y > self.y {
            self.turn_if_ceiling();
        }

        LemmingVerdict::Continue
    }

    fn tick_walker(&mut self, terrain: &Terrain) -> LemmingVerdict {
        let old_y = self.y;
        self.frame = (self.frame + 1) % self.animation_frame_count();

        self.x += self.direction.delta(1);

        if terrain.is_on_bounds(self.x) {
            self.direction = !self.direction;
        } else if terrain.is_solid(self.x, self.y) {
            let dy = terrain.delta_y_ascend(self.x, self.y - 1, MAX_JUMP + 1);

            if dy <= MAX_STEP_UP {
                self.y -= dy as i32;
            } else if dy <= MAX_JUMP {
                self.transition_to(Activity::Jumping);
                self.y -= JUMP_DISTANCE as i32;
            } else if self.climber {
                self.transition_to(Activity::Climbing);
            } else {
                self.direction = !self.direction;
            }
        } else {
            let dy = terrain.delta_y_descend(self.x, self.y, MAX_STEP_DOWN + 1);
            self.y += dy as i32;

            if dy > MAX_STEP_DOWN {
                self.transition_to(Activity::Falling(Default::default()));
            }
        }

        if old_y > self.y {
            self.turn_if_ceiling();
        }

        LemmingVerdict::Continue
    }

    fn tick_digger(
        &mut self,
        terrain: &mut Terrain,
        audio_event: &mut AudioEvent,
    ) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        let Activity::Digging(state) = &mut self.activity else {
            unreachable!();
        };

        let newborn = state.newborn;
        state.newborn = false;

        if newborn {
            terrain.dig(self.x + DIG_X_OFFSET, self.y - 2);
            terrain.dig(self.x + DIG_X_OFFSET, self.y - 1);
        }

        if self.frame == 0 || self.frame == 8 {
            let y = self.y;
            self.y += 1;

            if !terrain.dig(self.x + DIG_X_OFFSET, y) {
                self.transition_to(Activity::Falling(Default::default()));
            } else if terrain.is_steel(self.x, self.y) {
                self.transition_to(Activity::Walking);
                audio_event.play_fx(EFFECT_STEEL);
            }
        }

        LemmingVerdict::Continue
    }

    fn tick_basher(
        &mut self,
        terrain: &mut Terrain,
        audio_event: &mut AudioEvent,
    ) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();
        let cycle = self.frame % 16;

        if (2..=5).contains(&cycle) {
            terrain.bash(self.x, self.y, cycle - 2, self.direction);
            self.ignore_blocker = true;

            if self.frame == 5 {
                let dx = terrain.delta_x(
                    self.direction,
                    self.x + self.direction.delta(8),
                    self.y - 6,
                    BASH_CHECK_DISTANCE,
                );

                if dx == BASH_CHECK_DISTANCE {
                    self.transition_to(Activity::Walking);
                }
            }
        }

        if (11..=15).contains(&cycle) {
            self.x += self.direction.delta(1);

            if terrain.is_on_bounds(self.x) {
                self.turn_and_walk();
            }

            if matches!(self.activity, Activity::Bashing) {
                let dy = terrain.delta_y_descend(self.x, self.y, MAX_BASH_DOWN + 1);
                self.y += dy.min(MAX_BASH_DOWN + 1) as i32;

                if dy > MAX_BASH_DOWN {
                    self.transition_to(Activity::Falling(Default::default()));
                }
            }

            if matches!(self.activity, Activity::Bashing) {
                match self.can_bash(terrain) {
                    CanBashDecision::Ok => (),
                    CanBashDecision::Steel => {
                        audio_event.play_fx(EFFECT_STEEL);
                        self.turn_and_walk();
                    }
                    CanBashDecision::OneWay => self.turn_and_walk(),
                }
            }
        }

        LemmingVerdict::Continue
    }

    fn tick_miner(
        &mut self,
        terrain: &mut Terrain,
        audio_event: &mut AudioEvent,
    ) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        match self.frame {
            0 => self.y += 1,
            1 => {
                terrain.mine(self.x, self.y, 0, self.direction);
                self.ignore_blocker = true;
            }
            2 => {
                terrain.mine(self.x, self.y, 1, self.direction);
                self.ignore_blocker = true;
            }
            3 | 15 => {
                self.x += self.direction.delta(1);

                if terrain.is_on_bounds(self.x) {
                    self.turn_and_walk();
                    return LemmingVerdict::Continue;
                }

                self.x += self.direction.delta(1);

                if terrain.is_on_bounds(self.x) {
                    self.turn_and_walk();
                    return LemmingVerdict::Continue;
                }

                if self.frame == 3 {
                    self.y += 1;
                }

                if !terrain.is_solid(self.x, self.y) {
                    self.transition_to(Activity::Falling(Default::default()));
                    return LemmingVerdict::Continue;
                }

                if let Some(below) = terrain.terrain_at(self.x, self.y)
                    && (below.steel()
                        || below.one_way_right()
                        || (below.one_way_left() && self.direction == Direction::Right))
                {
                    audio_event.play_fx(EFFECT_STEEL);
                    self.turn_and_walk();
                }
            }
            _ => (),
        }

        LemmingVerdict::Continue
    }

    fn tick_blocker(&mut self, terrain: &mut Terrain) -> LemmingVerdict {
        if terrain.is_solid(self.x, self.y) {
            self.frame = (self.frame + 1) % self.animation_frame_count();
        } else {
            terrain.clear_block_field(self.x, self.y);
            self.transition_to(Activity::Walking);
        }

        LemmingVerdict::Continue
    }

    fn tick_climber(&mut self, terrain: &mut Terrain) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        if self.frame <= 3 {
            if !terrain.is_solid(self.x, self.y - 7 - self.frame as i32) {
                self.y = self.y - self.frame as i32 + 2;
                self.transition_to(Activity::Hoisting);

                self.turn_if_ceiling();
            }
        } else {
            self.y -= 1;

            let (_, foot_y) = self.animation.unwrap().foot();
            if self.y - (foot_y as i32) < MIN_HEAD_Y
                || terrain.is_solid(self.x - self.direction.delta(1), self.y - 8)
            {
                self.direction = !self.direction;
                self.transition_to(Activity::Falling(Default::default()));
                self.x += self.direction.delta(2);
            }
        }

        LemmingVerdict::Continue
    }

    fn tick_hoister(&mut self) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        if 0 < self.frame && self.frame <= 4 {
            self.y -= 2;
            self.turn_if_ceiling();
        } else if self.frame == 0 {
            self.transition_to(Activity::Walking);
            self.turn_if_ceiling();
        }

        LemmingVerdict::Continue
    }

    fn tick_builder(
        &mut self,
        terrain: &mut Terrain,
        audio_event: &mut AudioEvent,
    ) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        let Activity::Building(ActivityStateBuilding { bricks }) = &mut self.activity else {
            unreachable!()
        };

        match self.frame {
            9 => {
                terrain.lay_brick(self.x, self.y, self.direction);
                self.ignore_blocker = true;
            }
            10 if *bricks <= 3 => audio_event.play_fx(EFFECT_BUILDER_WARNING),
            10 if *bricks == 9 => {
                terrain.lay_brick(self.x, self.y, self.direction);
                self.ignore_blocker = true;
            }
            0 => {
                self.x += self.direction.delta(1);
                self.y -= 1;
                if terrain.is_on_bounds(self.x) || terrain.is_solid(self.x, self.y - 1) {
                    self.turn_and_walk();
                    self.turn_if_ceiling();

                    return LemmingVerdict::Continue;
                }

                self.x += self.direction.delta(1);
                if terrain.is_solid(self.x, self.y - 1) {
                    self.turn_and_walk();
                    self.turn_if_ceiling();

                    return LemmingVerdict::Continue;
                }

                *bricks -= 1;
                if *bricks == 0 {
                    self.transition_to(Activity::Shrugging);
                    self.turn_if_ceiling();

                    return LemmingVerdict::Continue;
                }

                if terrain.is_on_bounds(self.x)
                    || terrain.is_solid(self.x + self.direction.delta(2), self.y - 9)
                {
                    self.turn_and_walk();
                    self.turn_if_ceiling();

                    return LemmingVerdict::Continue;
                }

                let (_, foot_y) = LemmingAnimation::Building.foot();
                if self.y - (foot_y as i32) < MIN_HEAD_Y {
                    self.transition_to(Activity::Walking);
                    self.turn_if_ceiling();
                }
            }
            _ => (),
        };

        LemmingVerdict::Continue
    }

    fn tick_shrugger(&mut self) -> LemmingVerdict {
        self.frame += 1;
        if self.frame == LemmingAnimation::Shrugging.frame_count() {
            self.transition_to(Activity::Walking);
        }

        LemmingVerdict::Continue
    }

    fn turn_and_walk(&mut self) {
        self.direction = !self.direction;
        self.transition_to(Activity::Walking);
    }

    fn turn_if_ceiling(&mut self) {
        let (_, foot_y) = self.animation.unwrap().foot();

        if self.y - (foot_y as i32) < MIN_HEAD_Y {
            self.direction = !self.direction;
            self.y = CEILING_HIT_HEAD_RESET + foot_y as i32;

            if let Activity::Jumping = self.activity {
                self.transition_to(Activity::Walking);
            }
        }
    }

    fn tick_death(&mut self) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        if self.frame > 0 {
            LemmingVerdict::Continue
        } else {
            LemmingVerdict::Death
        }
    }

    fn tick_drowner(&mut self, terrain: &Terrain) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        if !terrain.is_solid(
            self.x + self.direction.delta(DROWNER_MIN_WALL_DISTANCE),
            self.y,
        ) {
            self.x += self.direction.delta(1);
        }

        if self.frame > 0 {
            LemmingVerdict::Continue
        } else {
            LemmingVerdict::Death
        }
    }

    fn tick_exiting(&mut self) -> LemmingVerdict {
        self.frame = (self.frame + 1) % self.animation_frame_count();

        if self.frame > 0 {
            LemmingVerdict::Continue
        } else {
            LemmingVerdict::Exit
        }
    }

    fn tick_ohno(&mut self, terrain: &mut Terrain, audio_event: &mut AudioEvent) -> LemmingVerdict {
        if self.frame == self.animation_frame_count() - 1 {
            self.set_health(LemmingHealth::Exploding, audio_event);

            if self.activity == Activity::Blocking {
                terrain.clear_block_field(self.x, self.y);
            }
        } else {
            self.frame += 1;

            let dy = terrain.delta_y_descend(self.x, self.y, FALL_DISTANCE_PER_FRAME);
            self.y += dy as i32;
        }

        LemmingVerdict::Continue
    }

    fn tick_exploding(&mut self, terrain: &mut Terrain) -> LemmingVerdict {
        if self.frame == 0 && !terrain.is_steel(self.x, self.y) {
            terrain.explode(self.x, self.y);
        }

        self.frame = 1;
        self.animation = None;

        if let Some(mut particle_frame) = self.particle_frame {
            particle_frame += 1;

            if particle_frame == NUM_PARTICLE_SETS {
                LemmingVerdict::Death
            } else {
                self.particle_frame = Some(particle_frame);
                LemmingVerdict::Continue
            }
        } else {
            self.particle_frame = Some(0);
            LemmingVerdict::Continue
        }
    }

    fn animation_frame_count(&self) -> usize {
        if let Some(animation) = self.animation {
            animation.frame_count()
        } else {
            1
        }
    }

    fn can_bash(&self, terrain: &Terrain) -> CanBashDecision {
        let probe = terrain
            .terrain_at(self.x + self.direction.delta(8), self.y - 8)
            .unwrap_or_default();

        if probe.steel() {
            return CanBashDecision::Steel;
        }

        if (probe.one_way_left() && self.direction == Direction::Right)
            || (probe.one_way_right() && self.direction == Direction::Left)
        {
            return CanBashDecision::OneWay;
        }

        CanBashDecision::Ok
    }

    fn assign_skill_unchecked(&mut self, terrain: &mut Terrain, skill: Skill) {
        match skill {
            Skill::Floater => self.floater = true,
            Skill::Climber => {
                if matches!(self.activity, Activity::Shrugging) {
                    self.transition_to(Activity::Walking)
                } else {
                    self.climber = true
                }
            }
            Skill::Basher => self.transition_to(Activity::Bashing),
            Skill::Blocker => {
                self.transition_to(Activity::Blocking);
                terrain.create_block_field(self.x, self.y);
            }
            Skill::Bomber => self.countdown = Some(EXPLODE_COUNTDOWN_TICKS),
            Skill::Builder => self.transition_to(Activity::Building(Default::default())),
            Skill::Digger => self.transition_to(Activity::Digging(Default::default())),
            Skill::Miner => self.transition_to(Activity::Mining),
        }
    }

    fn supports_skill_tier1(&self, terrain: &Terrain, skill: Skill) -> bool {
        match skill {
            Skill::Digger => !terrain.is_steel(self.x, self.y),
            Skill::Blocker => !terrain.block_field_overlaps(self.x, self.y),
            _ => true,
        }
    }

    fn supports_skill_tier2(&self, skill: Skill) -> bool {
        match skill {
            Skill::Floater if self.floater => return false,
            Skill::Climber if self.climber => return false,
            Skill::Bomber if self.countdown.is_some() => return false,
            _ => (),
        };

        match self.health {
            LemmingHealth::Exploding => false,
            LemmingHealth::OhNo => matches!(skill, Skill::Climber | Skill::Floater),
            LemmingHealth::Healthy => self.activity.supports_skill(skill),
        }
    }

    fn supports_skill_tier3(&self, skill: Skill, terrain: &Terrain) -> SelectionResult {
        match skill {
            Skill::Basher => match self.can_bash(terrain) {
                CanBashDecision::Ok => SelectionResult::Success,
                CanBashDecision::Steel => SelectionResult::Steel,
                CanBashDecision::OneWay => SelectionResult::Abort,
            },
            Skill::Miner => {
                let front = terrain
                    .terrain_at(self.x + self.direction.delta(8), self.y - 8)
                    .unwrap_or_default();

                let below = terrain.terrain_at(self.x, self.y).unwrap_or_default();

                if front.steel() {
                    SelectionResult::Steel
                } else if below.steel()
                    || (self.direction == Direction::Left && front.one_way_right())
                    || (self.direction == Direction::Right && front.one_way_left())
                {
                    SelectionResult::Abort
                } else {
                    SelectionResult::Success
                }
            }
            _ => SelectionResult::Success,
        }
    }
}

struct Terrain<'a> {
    bitmap: &'a mut Bitmap,
    map: &'a mut [TerrainProps],
    diff: &'a mut Vec<TerrainDiff>,
    mask_sprites: &'a [Sprite],
}

impl<'a> Terrain<'a> {
    fn new(
        bitmap: &'a mut Bitmap,
        map: &'a mut [TerrainProps],
        diff: &'a mut Vec<TerrainDiff>,
        mask_sprites: &'a [Sprite],
    ) -> Self {
        assert!((bitmap.width * bitmap.height) as usize == map.len());

        Self {
            bitmap,
            map,
            diff,
            mask_sprites,
        }
    }

    fn width(&self) -> u32 {
        self.bitmap.width
    }

    fn height(&self) -> u32 {
        self.bitmap.height
    }

    fn terrain_at(&self, x: i32, y: i32) -> Option<TerrainProps> {
        if y >= self.bitmap.height as i32 || y < 0 || x < 0 || x >= self.bitmap.width as i32 {
            None
        } else {
            Some(self.map[(x + y * self.bitmap.width as i32) as usize])
        }
    }

    fn is_solid(&self, x: i32, y: i32) -> bool {
        self.terrain_at(x, y)
            .is_some_and(|terrain_info| terrain_info.solid())
    }

    fn is_steel(&self, x: i32, y: i32) -> bool {
        self.terrain_at(x, y)
            .is_some_and(|terrain_info| terrain_info.steel())
    }

    fn delta_y_ascend(&self, x: i32, y: i32, limit: u32) -> u32 {
        let mut dy: u32 = 0;

        for i in 0..=limit {
            dy = i;
            let ypos = y - dy as i32;

            if !self.is_solid(x, ypos) {
                break;
            }
        }

        dy
    }

    fn delta_y_descend(&self, x: i32, y: i32, limit: u32) -> u32 {
        let mut dy: u32 = 0;

        for i in 0..=limit {
            dy = i;
            let ypos = y + dy as i32;

            if self.is_solid(x, ypos) {
                break;
            }
        }

        dy
    }

    fn delta_x(&self, direction: Direction, x: i32, y: i32, limit: u32) -> u32 {
        let mut dx: u32 = 0;

        for i in 0..=limit {
            dx = i;
            let xpos = x + direction.delta(dx);

            if self.is_solid(xpos, y) {
                break;
            }
        }

        dx
    }

    fn is_on_bounds(&self, x: i32) -> bool {
        x <= 0 || x >= self.width() as i32 - 1
    }

    fn line_extend(&self, x: i32, y: i32, width: u32) -> Option<(usize, usize)> {
        let terrain_width = self.width();
        let terrain_height = self.height();

        if y >= terrain_height as i32 || y < 0 {
            return None;
        }

        let x_start = x.max(0);
        let x_end = x.saturating_add_unsigned(width).min(terrain_width as i32);

        if x_end < 0 {
            return None;
        }

        let extend_start = (y * terrain_width as i32 + x_start) as usize;
        let extend_end = (y * terrain_width as i32 + x_end) as usize;

        Some((extend_start, extend_end))
    }

    fn dig(&mut self, x: i32, y: i32) -> bool {
        let Some((extend_start, extend_end)) = self.line_extend(x, y, DIG_LINE_WIDTH) else {
            return false;
        };

        if !self.map[extend_start..extend_end].iter().any(|t| t.solid()) {
            return false;
        }

        self.map[extend_start..extend_end]
            .iter_mut()
            .for_each(|terrain_prop| terrain_prop.set_solid(false));

        self.bitmap.data[extend_start..extend_end].fill(0);
        self.bitmap.transparency[extend_start..extend_end].fill(true);

        self.diff.push(TerrainDiff {
            x,
            y,
            kind: TerrainDiffKind::Dig,
        });

        true
    }

    fn lay_brick(&mut self, x: i32, y: i32, direction: Direction) -> bool {
        let x_start = match direction {
            Direction::Right => x,
            Direction::Left => x - 4,
        };

        let y_start = y - 1;

        let Some((extend_start, extend_end)) = self.line_extend(x_start, y_start, BRICK_LINE_WIDTH)
        else {
            return false;
        };

        self.map[extend_start..extend_end]
            .iter_mut()
            .for_each(|terrain_prop| terrain_prop.set_solid(true));

        self.bitmap.data[extend_start..extend_end].fill(BRICK_COLOR as u8);
        self.bitmap.transparency[extend_start..extend_end].fill(false);

        self.diff.push(TerrainDiff {
            x: x_start,
            y: y_start,
            kind: TerrainDiffKind::Brick,
        });

        true
    }

    fn explode(&mut self, x: i32, y: i32) {
        let left = x - 8;
        let top = y - 14;

        self.apply_mask(left, top, MaskSprite::Explosion, 0);
        self.diff.push(TerrainDiff {
            x: left,
            y: top,
            kind: TerrainDiffKind::Mask(MaskSprite::Explosion, 0),
        });
    }

    fn bash(&mut self, x: i32, y: i32, frame: usize, direction: Direction) {
        let (foot_x, foot_y) = LemmingAnimation::Bashing.foot();

        let left = x - foot_x as i32;
        let top = y - foot_y as i32;

        let mask_sprite = match direction {
            Direction::Left => MaskSprite::BashL,
            Direction::Right => MaskSprite::BashR,
        };

        self.apply_mask(left, top, mask_sprite, frame);
        self.diff.push(TerrainDiff {
            x: left,
            y: top,
            kind: TerrainDiffKind::Mask(mask_sprite, frame),
        });
    }

    fn mine(&mut self, x: i32, y: i32, frame: usize, direction: Direction) {
        let (foot_x, foot_y) = LemmingAnimation::Mining.foot();

        let left = x - foot_x as i32 + direction.delta(frame as u32);
        let top = y - foot_y as i32 + frame as i32;

        let mask_sprite = match direction {
            Direction::Left => MaskSprite::MineL,
            Direction::Right => MaskSprite::MineR,
        };

        self.apply_mask(left, top, mask_sprite, frame);
        self.diff.push(TerrainDiff {
            x: left,
            y: top,
            kind: TerrainDiffKind::Mask(mask_sprite, frame),
        });
    }

    fn block_field_overlaps(&self, x: i32, y: i32) -> bool {
        let terrain_width = self.width();

        let Some(Rect {
            x,
            y,
            width,
            height,
        }) = self.block_field_bounds(x, y)
        else {
            return false;
        };

        for iy in y..y + height as i32 {
            let extend_start = iy as usize * terrain_width as usize + x as usize;

            if self.map[extend_start..extend_start + width as usize]
                .iter()
                .any(|t| t.block_field() != BlockField::None)
            {
                return true;
            }
        }

        false
    }

    fn clear_block_field(&mut self, x: i32, y: i32) {
        let terrain_width = self.width();

        let Some(Rect {
            x,
            y,
            width,
            height,
        }) = self.block_field_bounds(x, y)
        else {
            return;
        };

        for iy in y..y + height as i32 {
            let extend_start = iy as usize * terrain_width as usize + x as usize;

            self.map[extend_start..extend_start + width as usize]
                .iter_mut()
                .for_each(|t| {
                    t.set_block_field(BlockField::None);
                });
        }
    }

    fn create_block_field(&mut self, x: i32, y: i32) {
        let terrain_height = self.height();

        let x_left = (x - 4) & !0x03;

        let y_top = ((y - 6) & !0x03).max(0);
        let y_bottom = ((y + 6) & !0x03).min(terrain_height as i32);

        if y_bottom < 0 || y_top >= terrain_height as i32 {
            return;
        }

        for iy in y_top..y_bottom {
            (x_left..x_left + 4).for_each(|ix| self.set_block_field_at(ix, iy, BlockField::Left));
            (x_left + 4..x_left + 8)
                .for_each(|ix| self.set_block_field_at(ix, iy, BlockField::Center));
            (x_left + 8..x_left + 12)
                .for_each(|ix| self.set_block_field_at(ix, iy, BlockField::Right));
        }
    }

    fn set_block_field_at(&mut self, x: i32, y: i32, block_field: BlockField) {
        let terrain_width = self.width();
        let terrain_height = self.height();

        if x < 0 || x >= terrain_width as i32 || y < 0 || y >= terrain_height as i32 {
            return;
        }

        self.map[y as usize * terrain_width as usize + x as usize].set_block_field(block_field);
    }

    fn block_field_bounds(&self, x: i32, y: i32) -> Option<Rect> {
        Rect::new((x - 4) & !0x03, (y - 6) & !0x03, 12, 12).intersect(&Rect::new(
            0,
            0,
            self.width(),
            self.height(),
        ))
    }

    fn apply_mask(&mut self, x: i32, y: i32, sprite: MaskSprite, frame: usize) {
        let sprite = &self.mask_sprites[sprite as usize];

        let Some(bounds) = Rect::new(x, y, sprite.width, sprite.height).intersect(&Rect::new(
            0,
            0,
            self.width(),
            self.height(),
        )) else {
            return;
        };

        let offset_x = (bounds.x - x) as u32;
        let offset_y = (bounds.y - y) as u32;
        let frame = &sprite.frames[frame];

        for iy in 0..bounds.height {
            for ix in 0..bounds.width {
                if frame.transparency[((offset_y + iy) * sprite.width + offset_x + ix) as usize] {
                    let index =
                        ((bounds.y as u32 + iy) * self.width() + bounds.x as u32 + ix) as usize;

                    self.map[index].set_solid(false);
                    self.bitmap.data[index] = 0;
                }
            }
        }
    }
}

impl Activity {
    pub fn default_animation(&self) -> LemmingAnimation {
        match self {
            Activity::Bashing => LemmingAnimation::Bashing,
            Activity::Blocking => LemmingAnimation::Blocking,
            Activity::Building(_) => LemmingAnimation::Building,
            Activity::Shrugging => LemmingAnimation::Shrugging,
            Activity::Climbing => LemmingAnimation::Climbing,
            Activity::Falling(_) => LemmingAnimation::Falling,
            Activity::Digging(_) => LemmingAnimation::Digging,
            Activity::Drowning => LemmingAnimation::Drowning,
            Activity::Exiting => LemmingAnimation::Exiting,
            Activity::Floating(_) => LemmingAnimation::PreUmbrella,
            Activity::Frying => LemmingAnimation::Frying,
            Activity::Mining => LemmingAnimation::Mining,
            Activity::Splatting => LemmingAnimation::Splatting,
            Activity::Walking => LemmingAnimation::Walking,
            Activity::Jumping => LemmingAnimation::Jumping,
            Activity::Hoisting => LemmingAnimation::Hoisting,
        }
    }

    pub fn supports_skill(&self, skill: Skill) -> bool {
        match self {
            Activity::Bashing => skill != Skill::Basher,
            Activity::Blocking => skill == Skill::Bomber,
            Activity::Shrugging => true,
            Activity::Building(_) => skill != Skill::Builder,
            Activity::Climbing | Activity::Hoisting => {
                matches!(skill, Skill::Bomber | Skill::Floater)
            }
            Activity::Falling(_) => {
                matches!(skill, Skill::Bomber | Skill::Floater | Skill::Climber)
            }
            Activity::Digging(_) => skill != Skill::Digger,
            Activity::Drowning => matches!(skill, Skill::Climber | Skill::Floater | Skill::Bomber),
            Activity::Exiting => matches!(skill, Skill::Climber | Skill::Floater | Skill::Bomber),
            Activity::Floating(_) => matches!(skill, Skill::Climber | Skill::Bomber),
            Activity::Frying => matches!(skill, Skill::Climber | Skill::Floater),
            Activity::Mining => skill != Skill::Miner,
            Activity::Splatting => false,
            Activity::Walking => true,
            Activity::Jumping => matches!(skill, Skill::Climber | Skill::Floater | Skill::Bomber),
        }
    }
}

fn skill_fallback_mode(skill: Skill) -> SelectionResult {
    if matches!(
        skill,
        Skill::Basher | Skill::Miner | Skill::Digger | Skill::Builder
    ) {
        SelectionResult::Fallback
    } else {
        SelectionResult::Abort
    }
}

impl Default for ActivityStateFalling {
    fn default() -> Self {
        Self {
            delta_y: FALL_DISTANCE_START_OFFSET,
        }
    }
}

impl Default for ActivityStateBuilding {
    fn default() -> Self {
        Self {
            bricks: BUILDER_BRICK_COUNT,
        }
    }
}

impl Default for ActivityStateDigging {
    fn default() -> Self {
        Self { newborn: true }
    }
}

#[path = "./simulation_test/mod.rs"]
#[cfg(test)]
mod test;
