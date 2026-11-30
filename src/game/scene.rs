use anyhow::Result;
use sdl3::{
    keyboard::{Keycode, Mod, Scancode},
    render::{Canvas, Texture},
    video::Window,
};

use crate::{geometry::Rect, state::GameState};

#[derive(Clone, Copy)]
#[allow(unused)]
pub struct MouseCoordinates {
    pub x: u32,
    pub y: u32,
    pub x_frac: f32,
    pub y_frac: f32,
}

#[derive(Clone, Copy)]
pub enum MouseButton {
    Left,
    Right,
}

#[derive(Clone, Copy)]
#[allow(unused)]
pub enum SceneEvent {
    KeyDown {
        keycode: Keycode,
        keymod: Mod,
        scancode: Scancode,
    },
    KeyDownRepeat {
        keycode: Keycode,
        keymod: Mod,
        scancode: Scancode,
    },
    KeyUp {
        keycode: Keycode,
        scancode: Scancode,
    },
    MouseMove(MouseCoordinates),
    MouseDown(MouseButton, MouseCoordinates),
    MouseUp(MouseButton, MouseCoordinates),
}

#[derive(Clone, Copy, PartialEq)]
pub enum CursorType {
    None,
    Crosshair,
    Box,
}

pub trait Compositor {
    fn add_layer(&mut self, texture_id: usize, width: u32, height: u32, destination: Rect);
}

pub trait Scene<'texture_creator> {
    fn width(&self) -> u32;
    fn height(&self) -> u32;
    fn opacity(&self) -> u8;

    fn emulate_right_mouse_buttom(&self) -> bool;

    fn set_is_fullscreen(&mut self, is_fullscreen: bool);
    fn set_mouse_enabled(&mut self, mouse_enabled: bool);

    fn cursor_type(&mut self) -> CursorType;

    fn dispatch_event(&mut self, event: SceneEvent);
    fn tick(&mut self, canvas: &mut Canvas<Window>, clock_musec: u64) -> Result<()>;
    fn next_tick_at_musec(&self) -> Option<u64>;

    fn is_complete(&self) -> bool;

    fn texture(&mut self, id: usize) -> Result<&mut Texture<'texture_creator>>;
    fn register_layers(&self, compositor: &mut dyn Compositor);

    fn draw(&mut self, canvas: &mut Canvas<Window>) -> Result<bool>;
    fn will_redraw(&self) -> bool;

    fn finish(self: Box<Self>) -> Option<GameState>;
}
