use crate::{
    scenes::scene_level::audio_event::AudioEvent,
    scenes::scene_level::simulation::{
        LemmingVerdict, Object, test::fixture::TerrainFixtureBuilder,
    },
    state::{Activity, Direction, LemmingAnimation, LemmingState, ObjectsState},
};

#[test]
fn splatting_advances_animation() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20).build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture = LemmingState::fixture(10, 10, Direction::Right, Activity::Splatting);
    let mut lemming = lemming_fixture.clone();

    let verdict = lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(verdict, LemmingVerdict::Continue);
    assert_eq!(
        lemming,
        LemmingState {
            frame: 1,
            ..lemming_fixture
        }
    );
}

#[test]
fn splatting_removes_lemming() {
    let mut terrain_fixture = TerrainFixtureBuilder::new(20, 20).build();

    let objects_fixture: Vec<Object> = Vec::new();
    let mut object_state_fixture: ObjectsState = Vec::new();

    let lemming_fixture = LemmingState {
        frame: LemmingAnimation::Splatting.frame_count() - 1,
        ..LemmingState::fixture(10, 10, Direction::Right, Activity::Splatting)
    };
    let mut lemming = lemming_fixture.clone();

    let verdict = lemming.tick(
        &mut terrain_fixture,
        &mut object_state_fixture,
        &objects_fixture,
        &mut AudioEvent::new(),
    );

    assert_eq!(verdict, LemmingVerdict::Death);
}
