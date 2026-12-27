use crate::{
    scenes::scene_level::audio_event::AudioEvent,
    scenes::scene_level::simulation::{
        JUMP_DISTANCE, Object, test::fixture::TerrainFixtureBuilder,
    },
    state::{Activity, Direction, LemmingAnimation, LemmingState, ObjectsState, TerrainProps},
};

const MIN_FOOT_Y: i32 = 5;
const CEILING_HIT_Y_RESET: i32 = MIN_FOOT_Y - 2;

#[test]
fn jumper_continues() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20)
        .with_col(10, 15, 4, TerrainProps::new())
        .build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture = LemmingState::fixture(10, 15, Direction::Right, Activity::Jumping);
    let mut lemming = lemming_fixture.clone();

    lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(
        lemming,
        LemmingState {
            y: 15 - JUMP_DISTANCE as i32,
            ..lemming_fixture
        }
    );
}

#[test]
fn jumper_continues_exact() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20)
        .with_col(10, 15, 3, TerrainProps::new())
        .build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture = LemmingState::fixture(10, 15, Direction::Right, Activity::Jumping);
    let mut lemming = lemming_fixture.clone();

    lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(
        lemming,
        LemmingState {
            y: 15 - JUMP_DISTANCE as i32,
            ..lemming_fixture
        }
    );
}

#[test]
fn jumper_clears_obstacle() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20)
        .with_col(10, 15, 2, TerrainProps::new())
        .build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture = LemmingState::fixture(10, 15, Direction::Right, Activity::Jumping);
    let mut lemming = lemming_fixture.clone();

    lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(
        lemming,
        LemmingState {
            y: 14,
            frame: 0,
            activity: Activity::Walking,
            animation: Some(LemmingAnimation::Walking),
            ..lemming_fixture
        }
    );
}

#[test]
fn jumper_clears_obstacle_exact() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20)
        .with_col(10, 15, 1, TerrainProps::new())
        .build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture = LemmingState::fixture(10, 15, Direction::Right, Activity::Jumping);
    let mut lemming = lemming_fixture.clone();

    lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(
        lemming,
        LemmingState {
            frame: 0,
            activity: Activity::Walking,
            animation: Some(LemmingAnimation::Walking),
            ..lemming_fixture
        }
    );
}

#[test]
fn jumper_hits_ceiling() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20)
        .with_col(10, MIN_FOOT_Y as u32 + 1, 3, TerrainProps::new())
        .build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture =
        LemmingState::fixture(10, MIN_FOOT_Y + 1, Direction::Right, Activity::Jumping);
    let mut lemming = lemming_fixture.clone();

    lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(
        lemming,
        LemmingState {
            y: CEILING_HIT_Y_RESET,
            frame: 0,
            direction: Direction::Left,
            activity: Activity::Walking,
            animation: Some(LemmingAnimation::Walking),
            ..lemming_fixture
        }
    );
}

#[test]
fn jumper_touches_ceiling() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20)
        .with_col(10, MIN_FOOT_Y as u32 + 1, 2, TerrainProps::new())
        .build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture =
        LemmingState::fixture(10, MIN_FOOT_Y + 1, Direction::Right, Activity::Jumping);
    let mut lemming = lemming_fixture.clone();

    lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(
        lemming,
        LemmingState {
            y: MIN_FOOT_Y,
            frame: 0,
            activity: Activity::Walking,
            animation: Some(LemmingAnimation::Walking),
            ..lemming_fixture
        }
    );
}
