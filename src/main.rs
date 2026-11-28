use std::env;
use std::fs;
use std::path::{Path, PathBuf};

struct Config {
    directory: PathBuf,
    pattern: String,
    replacement: String,
    prefix: Option<String>,
    suffix: Option<String>,
    dry_run: bool,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        print_help();
        return;
    }

    let config = match parse_config(&args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Ошибка: {}", e);
            print_help();
            return;
        }
    };

    if let Err(e) = run(config) {
        eprintln!("Ошибка выполнения: {}", e);
    }
}

fn parse_config(args: &[String]) -> Result<Config, String> {
    let mut directory = PathBuf::from(&args[1]);
    let mut pattern = String::new();
    let mut replacement = String::new();
    let mut prefix = None;
    let mut suffix = None;
    let mut dry_run = false;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--replace" => {
                if i + 2 < args.len() {
                    pattern = args[i + 1].clone();
                    replacement = args[i + 2].clone();
                    i += 3;
                } else {
                    return Err("Недостаточно аргументов для --replace".to_string());
                }
            }
            "--prefix" => {
                if i + 1 < args.len() {
                    prefix = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    return Err("Недостаточно аргументов для --prefix".to_string());
                }
            }
            "--suffix" => {
                if i + 1 < args.len() {
                    suffix = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    return Err("Недостаточно аргументов для --suffix".to_string());
                }
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
            }
            _ => return Err(format!("Неизвестный аргумент: {}", args[i])),
        }
    }

    if pattern.is_empty() && prefix.is_none() && suffix.is_none() {
        return Err("Нужно указать правило (replace, prefix или suffix)".to_string());
    }

    if !directory.exists() {
        return Err(format!("Директория не найдена: {:?}", directory));
    }

    Ok(Config {
        directory,
        pattern,
        replacement,
        prefix,
        suffix,
        dry_run,
    })
}

fn run(config: Config) -> std::io::Result<()> {
    let entries = fs::read_dir(&config.directory)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Some(new_name) = transform_filename(&path, &config) {
                let mut new_path = path.clone();
                new_path.set_file_name(new_name);

                if config.dry_run {
                    println!("[DRY-RUN] {:?} -> {:?}", path.file_name().unwrap(), new_path.file_name().unwrap());
                } else {
                    println!("{:?} -> {:?}", path.file_name().unwrap(), new_path.file_name().unwrap());
                    fs::rename(&path, &new_path)?;
                }
            }
        }
    }
    Ok(())
}

fn transform_filename(path: &Path, config: &Config) -> Option<String> {
    let file_name = path.file_name()?.to_str()?.to_string();
    let mut new_name = file_name.clone();

    // 1. Replacement
    if !config.pattern.is_empty() {
        new_name = new_name.replace(&config.pattern, &config.replacement);
    }

    // 2. Prefix
    if let Some(pre) = &config.prefix {
        new_name = format!("{}{}", pre, new_name);
    }

    // 3. Suffix
    if let Some(suf) = &config.suffix {
        new_name = format!("{}{}", new_name, suf);
    }

    if new_name == file_name {
        return None;
    }

    Some(new_name)
}

fn print_help() {
    println!("Использование: rename_tool <путь_к_папке> [опции]");
    println!("\nОпции:");
    println!("  --replace <что> <на_что>  Заменить текст в имени файла");
    println!("  --prefix <текст>          Добавить префикс");
    println!("  --suffix <текст>          Добавить суффикс");
    println!("  --dry-run                 Показать изменения без применения");
    println!("\nПримеры:");
    println!("  rename_tool . --replace .txt .bak");
    println!("  rename_tool ./files --prefix IMG_");
    println!("  rename_tool . --suffix _old --dry-run");
}
