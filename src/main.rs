use std::{
    collections::{HashMap, HashSet},
    env::args,
    fs::{self, File},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

fn main() {
    let in_path = args().skip(1).next().unwrap();
    let out_path = args().skip(2).next().unwrap();

    let torrents = fs::read_dir(in_path)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| matches!(p.extension().map(|s| s.to_str()).flatten(), Some("resume")))
        .map(|p| (p.clone(), fs::read(p).unwrap()))
        .map(|(path, data)| {
            println!("parsing {path:?}");
            (
                path.file_stem().unwrap().to_str().unwrap().to_owned(),
                parse_resume(data),
            )
        })
        .map(
            |(
                path,
                ParsedResume {
                    destination,
                    filesl_first,
                },
            )| {
                // let destination = match destination.file_name().map(|s| s.to_str()).flatten() {
                //     Some("movies") => PathBuf::from("/mnt/tank/torrents/data/films"),
                //     Some("shows") => PathBuf::from("/mnt/tank/torrents/data/tv"),
                //     s => panic!("{s:?}"),
                // };
                let torrent_dir = filesl_first.components().next().unwrap();

                (path, destination.join(torrent_dir))
            },
        )
        .map(|(info_hash, output_folder)| SerializedTorrent {
            info_hash,
            trackers: HashSet::new(),
            output_folder,

            is_paused: true,
        })
        .enumerate()
        .collect();

    let out = File::create(out_path).unwrap();
    serde_json::to_writer_pretty(out, &SerializedSessionDatabase { torrents }).unwrap();
}

fn parse_resume(bytes: Vec<u8>) -> ParsedResume {
    let destination = parse_key_value(&bytes, b"destination");
    let filesl_first = parse_key_value(&bytes, b"filesl");

    ParsedResume {
        destination,
        filesl_first,
    }
}

fn parse_key_value(bytes: &[u8], key: &[u8]) -> PathBuf {
    let mut pos = 0usize;

    loop {
        if &bytes[pos..pos + key.len()] == key {
            let length_bytes = bytes[pos + key.len()..]
                .iter()
                .copied()
                .take_while(|b| (*b as char).is_numeric())
                .collect::<Vec<_>>();
            let value_length: usize = str::from_utf8(&length_bytes).unwrap().parse().unwrap();

            let value_start = pos + key.len() + length_bytes.len() + 1;

            let value = str::from_utf8(&bytes[value_start..value_start + value_length]).unwrap();

            return PathBuf::from(value);
        } else {
            pos += 1;
        }
    }
}

struct ParsedResume {
    destination: PathBuf,
    filesl_first: PathBuf,
}

#[derive(Serialize, Deserialize, Default)]
struct SerializedSessionDatabase {
    torrents: HashMap<usize, SerializedTorrent>,
}

#[derive(Serialize, Deserialize)]
struct SerializedTorrent {
    info_hash: String,
    trackers: HashSet<String>,
    output_folder: PathBuf,
    is_paused: bool,
}
