use std::{env::current_dir, fs::{create_dir_all, exists}, io, path::{Path, PathBuf}};

use clap::{Parser, Subcommand};
use std::fs;

#[derive(Debug, Parser)]
struct Args {
	#[command(subcommand)]
	action: Actions
}

#[derive(Debug, Subcommand)]
enum Actions {
	Init {
		/// The namespec of the source template
		template: String,
		/// The directory to initialize
		/// If none, defaults to current directory.
		path: Option<PathBuf>,
	},
	/// Adds a new template to the templates folder.
	Add {
		/// The namespec to give to the template.
		template: String,
		/// If none, defaults to current directory.
		path: Vec<PathBuf>,
	},
	List
}

fn main() -> Result<(), &'static str> {
	let args = Args::parse();
	let template_dir = dirs::template_dir().expect("Template dir undefined.");

	match args.action {
		Actions::Init { template, path } => {
			let target_project_path: &PathBuf = if let Some(path) = &path {
				path
			} else {
				&current_dir().unwrap()
			};

			if let Some(_) = create_dir_all(target_project_path).ok() {
			} else {
				return Err("Unable to create target dir.")
			}

			let template_spec = PathBuf::from_iter(template.split('/'));
			let template_path = &template_dir.join(template_spec);

			let result = copy_dir_all(template_path, target_project_path);
			if let Some(result) = result.ok() {
				println!("{result:?}");
			} else {
				return Err("Could not copy template.");
			}

			println!("Initialized project with the template successfully.")
		},
		Actions::Add { template, path } => {
			let source_template_path: Vec<PathBuf> = if !path.is_empty() {
				path
			} else {
				vec![current_dir().unwrap()]
			};

			for file in &source_template_path {
				let existence = exists(file);
				if let Some(path_exists) = existence.as_ref().ok() {
					if !path_exists {
						return Err("Path does not exist.");
					}
				} else {
					return Err("Unable to know if input directory exists.")
				}
			}

			let template_spec = PathBuf::from_iter(template.split('/'));
			let new_template_path = &template_dir.join(template_spec);

			if let Some(_) = create_dir_all(new_template_path).err() {
				return Err("Could not create template.");
			}

			for file in &source_template_path {
				let result = copy_dir_all(file, new_template_path);
				if let Some(result) = result.ok() {
					println!("{result:?}");
				} else {
					return Err("Could not copy input template.");
				}
			}

			println!("Created template successfully.")
		},
		Actions::List => {
			if let Some(_) = tree(template_dir).err() {
				return Err("Could not list templates.");
			};
		},
	}

	return Ok(());
}

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn tree(dir: impl AsRef<Path>) -> io::Result<()> {
	for entry in fs::read_dir(dir)? {
		let entry = entry?;
		let ty = entry.file_type()?;
		if ty.is_dir() {
			let display = entry.path();
			println!("{display:?}");
			tree(entry.path())?;
		}
	}
	Ok(())
}
