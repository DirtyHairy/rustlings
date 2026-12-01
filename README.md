# What is this?

This is a replacement engine for the DOS game Lemmings. It is built
as a drop-in replacement for the original DOS executable with pixel-exact
physics and high-quality upscaled graphics rendered at the native screen refresh
rate.

The only missing feature at this point is audio; other than that, the game
is fully playable and working.

Graphics make heavy use of GPU rendering. SDL software rendering works, but
expect a hefty CPU load without acceleration. With acceleration, CPU load is
minimal (as it should be for something that ran on a 80286 😛).

<img src="doc/images/main.png" width="400" alt="The main menu"></img>
<img src="doc/images/briefing.png" width="400" alt="Ready for liftoff"></img>
<img src="doc/images/ingame_1.png" width="400" alt="A BeastII of a level"></img>
<img src="doc/images/fiery_death.png" width="400" alt="Rock bottom"></img>
<img src="doc/images/ingame_2.png" width="400" alt="On the way home"></img>
<img src="doc/images/debrief.png" width="400" alt="Let's try the next"></img>

# Getting Rustlings

Either grab a binary for your platform from the [releases](https://github.com/DirtyHairy/rustlings/releases)
page or build Rustlings yourself (see below).

# Running

Just drop the binary next to the data files and start it. You can also point the
game to the data files via

```
$ ./target/release/rustlings <path to DOS files>
```

## Command line options

Rustlings supports the following command line options

* `--video-driver`: Specify the SDL video driver to use. Leave blank to show possible
  drivers.
* `--disable-vsync`: Disable vsync.
* `--disable-frame-sync`: Rustlings tries to achieve smooth gameplay by syncing
  to the display refresh rate. However, this causes the game to run at slightly
  different speeds depending on the refresh rate and comes at the cost of
  slightly higher CPU usage. This option disables the sync and lets the game
  run freely.
* `--version`: Dump version and exit.

# Playing

Gameplay works just the same as it did in DOS, including most quirks and bugs
of the original.

## Keybindings:

'Meta' refers to any of ctrl / alt / command.

### All screens

- **meta enter**: toggle full screen
- **meta q**: quit game

### Main menu

- **F1 / Enter / Space / Left Click**: start game
- **F2**: enter code
- **F3**: toggle audio (currently not functional)
- **Up / Down**: change difficulty level
- **Escape**: quit game

### Briefing screen

- **Page down / up**: next / previous level
- **Enter / Space / Left click** launch current level

### Ingame

- **Left / right**: scroll (hold shift or right mouse button for fast scrolling)
- **1 -- 8**: switch skill
- \+ / - : change release rate
- **Shift**: hold to emulate right mouse button
- **Escape**: exit level early
- **p**: pause
- **meta space**: hold to run at 4x speed
- **shift space**: step single frame in pause mode

### Debriefing screen

- **Enter / Space / Left click** Launch next level / retry current level


# Building

You need Rust, Cargo and SDL3 (optional) installed. Do

```
$ cargo build -r
```

in order to do an optimized build. The game builds and runs on MacOS, Linux and
Windows.

If you don't have SDL3 installed (looking at you, Windows), you can do

```
$ cargo build --features sdl3/build-from-source-static -r
```

to build and link SDL3 statically on-the-fly.


# References

- [File formats](https://www.camanis.net/lemmings/tools.php) on the Lemmings
  archive
- I use the [Lemmix](https://github.com/ericlangedijk/Lemmix) source as a
  reference for game physics (together with pixel-by-pixel comparisions against
  screen recordings from dosbox)
- Several details like the level code encoding are reverse engineered from the
  original DOS binary with [Ghidra](http://ghidra.net)

# License

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version.
