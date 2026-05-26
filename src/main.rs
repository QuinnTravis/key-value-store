use std::collections::HashMap;
use std::io;

fn main() {
    let mut map: HashMap<String, u32> = HashMap::new();

    loop {
        let mut input = String::new();

        println!("> ");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let my_command = parse_input(&input);

        match my_command {
            Some(Functions::SET(name, number)) => {
                set(&mut map, name, number)
            }

            Some(Functions::GET(name)) => {
                get(&map, name)
            }

            Some(Functions::DELETE(name)) => {
                delete(&mut map, name)
            }

            None => println!("Invalid Command"),
        }
    }
}

fn parse_input(input: &str) -> Option<Functions> {
    let mut text = input.split_whitespace();

    let command = text.next();
    let name = text.next();
    let number = text.next();

    match (command, name, number) {
        (Some("SET"), Some(id_name), Some(num_str)) => {
            match num_str.parse::<u32>() {
                Ok(parsed_num) => {
                    Some(Functions::SET(
                        id_name.to_string(),
                        parsed_num,
                    ))
                }

                Err(_) => {
                    println!("ID must be a valid number");
                    None
                }
            }
        }

        (Some("GET"), Some(id_name), None) => {
            Some(Functions::GET(id_name.to_string()))
        }

        (Some("DELETE"), Some(id_name), None) => {
            Some(Functions::DELETE(id_name.to_string()))
        }

        _ => {
            println!("Invalid command format");
            None
        }
    }
}

fn set(
    map: &mut HashMap<String, u32>,
    name: String,
    number: u32,
) {
    map.insert(name.clone(), number);

    println!("{} assigned to locker {}", name, number);
}

fn get(
    map: &HashMap<String, u32>,
    name: String,
) {
    if let Some(number) = map.get(&name) {
        println!("{}", number);
    } else {
        println!("{} is not in the room", name);
    }
}

fn delete(
    map: &mut HashMap<String, u32>,
    name: String,
) {
    if let Some(number) = map.remove(&name) {
        println!(
            "Removed {} from locker {}",
            name,
            number
        );
    } else {
        println!("{} is not in the room", name);
    }
}

enum Functions {
    SET(String, u32),
    GET(String),
    DELETE(String),
}
