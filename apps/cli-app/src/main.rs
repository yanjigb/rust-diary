use chrono::{DateTime, Utc};
use clap::Parser;
use owo_colors::OwoColorize;
use serde::Serialize;
use std::{
    fs::{self, metadata},
    path::{Path, PathBuf},
};
use strum_macros::Display;
use tabled::{
    Table, Tabled,
    settings::{
        Color, Style,
        object::{Columns, Rows},
    },
};

#[derive(Debug, Display, Serialize)]
enum EntryType {
    File,
    Dir,
}

#[derive(Debug, Tabled, Serialize)]
struct FileEntry {
    #[tabled{
        rename="Name"
    }]
    name: String,
    #[tabled{
        rename="Size B"
    }]
    len_bytes: u64,
    #[tabled{
        rename="Type"
    }]
    e_type: EntryType,
    modified: String,
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = "Best cli command ever")]
struct CLI {
    path: Option<PathBuf>,
    #[arg(short, long)]
    json: bool,
}

fn main() {
    let cli = CLI::parse();m
    let path = cli.path.unwrap_or(PathBuf::from("."));

    if let Ok(does_exist) = fs::exists(&path) {
        if does_exist {
            if cli.json {
                let get_files = get_files(&path);

                println!("{}", serde_json::to_string(&get_files).unwrap_or("Can't parse json".to_string()));
            } else {
                print_table(path);
            }
        } else {
            println!("{}", "Path does not exist".red());
        }
    } else {
        println!("{}", "Error reading directory".red());
    }
}

fn print_table(path: PathBuf) {
    let get_files = get_files(&path);
    let mut table = Table::new(get_files);
    table.with(Style::rounded());
    table.modify(Columns::first(), Color::FG_BRIGHT_CYAN);
    table.modify(Columns::one(2), Color::FG_BRIGHT_MAGENTA);
    table.modify(Columns::one(3), Color::FG_BRIGHT_YELLOW);
    table.modify(Rows::first(), Color::FG_BRIGHT_GREEN);

    println!("{}", table);
}

fn get_files(path: &Path) -> Vec<FileEntry> {
    let mut data = Vec::default();

    if let Ok(read_dir) = fs::read_dir(path) {
        for entry in read_dir {
            if let Ok(file) = entry {
                map_data(&mut data, file);
            }
        }
    }

    data
}

fn map_data(data: &mut Vec<FileEntry>, file: fs::DirEntry) {
    if let Ok(metadata) = fs::metadata(&file.path()) {
        data.push(FileEntry {
            name: file
                .file_name()
                .into_string()
                .unwrap_or("unknown name".into()),
            len_bytes: metadata.len(),
            modified: if let Ok(modi) = metadata.modified() {
                let date: DateTime<Utc> = modi.into();

                format!("{}", date.format("%a %b %e %Y"))
            } else {
                String::default()
            },
            e_type: if metadata.is_dir() {
                EntryType::Dir
            } else {
                EntryType::File
            },
        })
    }
}
