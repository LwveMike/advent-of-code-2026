use std::{
    collections::HashMap,
    env::{self, current_dir},
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
};

#[derive(Debug)]
enum ApplicationError {
    InputNotProvided,
}

impl std::fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            ApplicationError::InputNotProvided => {
                write!(f, "You should set `INPUT_FILE` or at least have a cwd")
            }
        }
    }
}

impl Error for ApplicationError {}

fn get_input_file_path() -> Result<PathBuf, ApplicationError> {
    if let Ok(maybe_path) = env::var("INPUT_FILE") {
        return Ok(Path::new(&maybe_path).to_owned());
    }

    if let Ok(implicit_path) = current_dir() {
        return Ok(implicit_path.join("storage/crates_ids.txt"));
    }

    Err(ApplicationError::InputNotProvided)
}

fn compute_score(freq: Vec<&(String, usize)>) -> usize {
    freq.iter().fold(1, |mut acc: usize, entry| {
        match entry.0.parse::<usize>() {
            Ok(v) => acc *= v,
            Err(_) => {
                eprintln!("Id found was not a uszie")
            }
        }

        acc
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    const N_FREQUENT: usize = 3;

    let input_path = get_input_file_path()?;

    let content = fs::read_to_string(input_path).expect("File should exist.");

    let mut frequencies: Vec<(String, usize)> = content
        .split("\n")
        .fold(HashMap::new(), |mut acc: HashMap<String, usize>, id| {
            let value = acc.entry(id.to_owned()).or_insert(0);

            *value += 1;

            acc
        })
        .into_iter()
        .collect();

    frequencies.sort_by(|itm_a, itm_b| itm_b.1.cmp(&itm_a.1));

    let most_freq = frequencies.iter().take(N_FREQUENT).collect();
    let least_freq = frequencies.iter().rev().take(N_FREQUENT).collect();

    let most_freq_score = compute_score(most_freq);
    let least_freq_score = compute_score(least_freq);

    println!("Most freq score: {}", most_freq_score);
    println!("Least freq score: {}", least_freq_score);

    Ok(())
}
