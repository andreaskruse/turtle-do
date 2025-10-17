use std::io::{Read, Write};
use std::process;
use std::{env, fs, path::Path};

// tdo init
// tdo checkout -p <new_project>
// tdo checkout <another_project>
// tdo add "This is a new task"
// tdo del 123
// tdo complete 123
// tdo list

// .project.<name>
// .project.active

const ROOT: &str = "./.turtledo/";
const HEAD: &str = "./.turtledo/HEAD";

fn main() {
    let command = match Cli::parse() {
        Ok(c) => c,
        Err(e) => {
            CommandError::print(e);
            process::exit(1);
        }
    };

    match command {
        Cli::Initialize(p) => initialize(&p),
        Cli::List => list_tasks(),
        Cli::Add(task) => add_task(&task),
        Cli::Delete(id) => delete_task(&id),
        Cli::Finished(id) => mark_as_finished(&id),
        Cli::Unfinished(id) => mark_as_unfinished(&id),
        Cli::NewProject(p) => new_project(&p),
        Cli::Project(p) => change_project(&p),
    }
}

enum CommandError {
    NoArguments,
    MissingArguments,
    NotFound,
    WrongCommand,
}

// TODO: Make some LISP comparison to suggest closest command.
impl CommandError {
    fn print(self) {
        match self {
            Self::NoArguments => println!("No arguments parsed"),
            Self::MissingArguments => println!("Missing argument"),
            Self::NotFound => println!("Task not found"),
            Self::WrongCommand => println!("Command not found"),
        }
    }
}

enum Cli {
    Initialize(String),
    List,
    Project(String),
    NewProject(String),
    Add(String),
    Delete(String),
    Finished(String),
    Unfinished(String),
}

impl Cli {
    fn parse() -> Result<Cli, CommandError> {
        let mut args = env::args();
        // Skip the first argument being the file running.
        args.next();

        match args.next().as_deref() {
            Some("checkout") => match args.next().as_deref() {
                Some("-p") => match args.next().as_deref() {
                    Some(p) => Ok(Cli::NewProject(p.to_string())),
                    None => Err(CommandError::MissingArguments),
                },
                Some(p) => Ok(Cli::Project(p.to_string())),
                None => Err(CommandError::MissingArguments),
            },
            Some("init") => match args.next().as_deref() {
                Some(p) => Ok(Cli::Initialize(p.to_string())),
                None => Err(CommandError::MissingArguments),
            },
            Some("list") => Ok(Cli::List),
            Some("add") => match args.next() {
                Some(s) => Ok(Cli::Add(s)),
                None => Err(CommandError::MissingArguments),
            },
            Some("-rm") => Ok(Cli::Delete("0".to_string())),
            Some("done") => match args.next().as_deref() {
                Some("-r") => match args.next() {
                    Some(id) => Ok(Cli::Unfinished(id)),
                    None => Err(CommandError::MissingArguments),
                },
                Some(id) => Ok(Cli::Finished(id.to_string())),
                None => Err(CommandError::MissingArguments),
            },
            None => Err(CommandError::NoArguments),
            _ => Err(CommandError::WrongCommand),
        }
    }
}

fn delete_task(id: &str) {
    panic_if_project_does_not_exist();

    println!("TODO: This is shit: {}", id);
    CommandError::print(CommandError::NotFound);
}

fn mark_as_finished(id: &str) {
    panic_if_project_does_not_exist();

    println!("TODO: mark and completed {}", id);
    CommandError::print(CommandError::NotFound);
}

fn mark_as_unfinished(id: &str) {
    panic_if_project_does_not_exist();

    println!("TODO: revoke completed {}", id);
    CommandError::print(CommandError::NotFound);
}

fn change_project(project: &str) {
    panic_if_project_does_not_exist();

    match set_active_project(&project) {
        Ok(_) => (),
        Err(err) => {
            eprint!("Failed to checkout: {}", err.to_string());
        }
    };
}

fn new_project(project: &str) {
    panic_if_project_does_not_exist();

    if let Err(err) = create_new_project_file(&project) {
        eprintln!("Could not create new project: {}", err.to_string());
        process::exit(1);
    }

    match set_active_project(&project) {
        Ok(_) => (),
        Err(err) => {
            eprint!("{}", err.to_string());
            println!("Project created but failed to checkout. Do it manually.");
        }
    };
}

fn add_task(task: &str) {
    panic_if_project_does_not_exist();

    let active_p = match read_active_project() {
        Ok(s) => s,
        Err(err) => {
            eprint!("Could not read active project: {}", err.to_string());
            process::exit(1);
        }
    };

    let filename = ROOT.to_owned() + &active_p;
    let text = String::from("[ ] - ") + task;

    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(filename)
        .expect("Could not write to file");
    if let Err(err) = writeln!(file, "{}", text) {
        eprintln!("Could not add task: {}", err.to_string());
    }
}

fn list_tasks() {
    panic_if_project_does_not_exist();

    let filename = get_active_project_file();
    if let Ok(tasks) = fs::read_to_string(&filename) {
        for t in tasks.split("\n") {
            println!("{}", t);
        }
    } else {
        eprint!("Could not list tasks");
    }
}

fn create_root(project: &str) -> Result<(), anyhow::Error> {
    fs::create_dir(ROOT)?;

    // Create HEAD file keeping track of the checked out project.
    let file = ROOT.to_owned() + "HEAD";
    let mut buffer = fs::File::create(file)?;
    buffer.write(project.as_bytes())?;

    create_new_project_file(&project)?;
    Ok(())
}

fn create_new_project_file(project: &str) -> Result<(), anyhow::Error> {
    let filename = get_project_file(&project);

    if !fs::exists(&filename).unwrap() {
        eprint!("Project already exists");
        process::exit(1);
    }

    fs::File::create_new(filename)?;
    Ok(())
}

fn initialize(project: &str) {
    match create_root(&project) {
        Ok(_) => println!("New TurtleDo project started!"),
        Err(e) => {
            eprint!("{}", e.to_string());
            match fs::remove_dir(ROOT) {
                Ok(_) => (),
                Err(e) => {
                    eprint!("{}", e.to_string());
                    println!("Project creation failed");
                    println!("Remove .turtledo folder and try again");
                }
            };
        }
    }
}

fn set_active_project(project: &str) -> Result<(), anyhow::Error> {
    fs::write(HEAD, &project)?;
    Ok(())
}

fn read_active_project() -> Result<String, anyhow::Error> {
    let mut file = fs::File::open(HEAD)?;
    let mut buffer = String::new();

    file.read_to_string(&mut buffer)?;
    Ok(buffer)
}

fn get_active_project_file() -> String {
    let active_p = match read_active_project() {
        Ok(s) => s,
        Err(err) => {
            eprint!("Could not read active project: {}", err.to_string());
            process::exit(1);
        }
    };
    get_project_file(&active_p)
}

fn get_project_file(project: &str) -> String {
    ROOT.to_owned() + project
}

fn panic_if_project_does_not_exist() {
    if !Path::new(ROOT).exists() {
        panic!("No project found. Initialize a new one");
    };
}
