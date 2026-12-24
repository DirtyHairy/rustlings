mod cmd;

use std::path::Path;

use anyhow::Result;
use clap::{Arg, ArgMatches, Command, value_parser};

const ARG_GAME_DATA_PATH: &str = "GAME_DATA_PATH";
const ARG_DAT_FILE_PATH: &str = "DAT_FILE";
const ARG_DESTINATION_PATH: &str = "DESTINATION_PATH";

fn game_data_path(matches: &ArgMatches) -> &Path {
    Path::new(
        matches
            .get_one::<String>(ARG_GAME_DATA_PATH)
            .expect("unreachable"),
    )
}

fn main() -> Result<()> {
    let arg_data_path = Arg::new(ARG_GAME_DATA_PATH)
        .required(true)
        .help("path to lemmings data files")
        .index(1);

    let mut command = Command::new("rustlings-tools")
        .about("rustlings tools")
        .subcommand(
            Command::new("sprites")
                .about("display lemming sprites")
                .arg(arg_data_path.clone()),
        )
        .subcommand(
            Command::new("tilesets")
                .about("display tilesets")
                .arg(arg_data_path.clone()),
        )
        .subcommand(
            Command::new("decode-dat")
                .about("decode dat file into sections")
                .arg(
                    Arg::new(ARG_DAT_FILE_PATH)
                        .help("dat file to decode")
                        .required(true)
                        .index(1),
                ),
        )
        .subcommand(
            Command::new("view-levels")
                .about("view levels in dat file")
                .arg(
                    Arg::new(ARG_GAME_DATA_PATH)
                        .required(true)
                        .help("path to lemmings data files")
                        .index(1),
                )
                .arg(
                    Arg::new("level")
                        .help("start with level")
                        .short('l')
                        .long("level"),
                ),
        )
        .subcommand(
            Command::new("decode-levels")
                .about("decode level data into files")
                .arg(
                    Arg::new(ARG_GAME_DATA_PATH)
                        .required(true)
                        .help("path to lemmings data files")
                        .index(1),
                )
                .arg(
                    Arg::new(ARG_DESTINATION_PATH)
                        .required(true)
                        .help("destination path")
                        .index(2),
                ),
        )
        .subcommand(
            Command::new("dump-object-info")
                .about("dump object info for all tilesets")
                .arg(
                    Arg::new(ARG_GAME_DATA_PATH)
                        .required(true)
                        .help("path to lemmings data files")
                        .index(1),
                ),
        )
        .subcommand(
            Command::new("dump-fonts")
                .arg(
                    Arg::new(ARG_GAME_DATA_PATH)
                        .required(true)
                        .help("path to lemmings data files")
                        .index(1),
                )
                .about("dump fonts"),
        )
        .subcommand(
            Command::new("render-audio")
                .arg(
                    Arg::new(ARG_GAME_DATA_PATH)
                        .required(true)
                        .help("path to lemmings data files")
                        .index(1),
                )
                .arg(
                    Arg::new("OUTPUT FILE")
                        .required(true)
                        .help("output .wav file")
                        .index(2),
                )
                .arg(
                    Arg::new("tune")
                        .help("tune index")
                        .default_value("0")
                        .value_parser(value_parser!(u8))
                        .short('t'),
                )
                .arg(
                    Arg::new("fx")
                        .help("FX index")
                        .default_value("0")
                        .value_parser(value_parser!(u8))
                        .short('x'),
                )
                .arg(
                    Arg::new("time")
                        .help("render time [seconds]")
                        .default_value("10")
                        .value_parser(value_parser!(u32))
                        .short('s'),
                )
                .about("render audio to wav"),
        )
        .subcommand(
            Command::new("play-audio").arg(
                Arg::new(ARG_GAME_DATA_PATH)
                    .required(true)
                    .help("path to lemmings data files")
                    .index(1),
            ),
        );

    let matches = command.clone().get_matches();

    match matches.subcommand() {
        Some(("sprites", subcommand_matches)) => {
            cmd::sprites::main(game_data_path(subcommand_matches))
        }

        Some(("tilesets", subcommand_matches)) => {
            cmd::tilesets::main(game_data_path(subcommand_matches))
        }

        Some(("decode-dat", subcommand_matches)) => cmd::decode_dat::main(
            subcommand_matches
                .get_one::<String>(ARG_DAT_FILE_PATH)
                .expect("unreachable"),
        ),

        Some(("view-levels", subcommand_matches)) => cmd::view_levels::main(
            game_data_path(subcommand_matches),
            subcommand_matches.get_one::<String>("level"),
        ),

        Some(("decode-levels", subcommand_matches)) => cmd::decode_levels::main(
            game_data_path(subcommand_matches),
            subcommand_matches
                .get_one::<String>(ARG_DESTINATION_PATH)
                .expect("unreachable"),
        ),

        Some(("dump-object-info", subcommand_matches)) => {
            cmd::dump_object_info::main(game_data_path(subcommand_matches))
        }

        Some(("dump-fonts", subcommand_matches)) => {
            cmd::dump_fonts::main(game_data_path(subcommand_matches))
        }

        Some(("render-audio", subcommand_matches)) => cmd::render_audio::main(
            game_data_path(subcommand_matches),
            Path::new(subcommand_matches.get_one::<String>("OUTPUT FILE").unwrap()),
            *subcommand_matches.get_one::<u8>("tune").unwrap(),
            *subcommand_matches.get_one::<u8>("fx").unwrap(),
            *subcommand_matches.get_one::<u32>("time").unwrap(),
        ),

        Some(("play-audio", subcommand_matches)) => {
            cmd::play_audio::main(game_data_path(subcommand_matches))
        }

        _ => command.print_help().map_err(anyhow::Error::from),
    }
}
