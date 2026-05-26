use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write}; 
use std::net::{TcpListener, TcpStream};

fn main() -> std::io::Result<()> {
    let mut map: HashMap<String, u32> = HashMap::new();
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    
    println!("Server listening on port 8080...");

    for stream in listener.incoming() {
        let stream = stream?;
        println!("A new client connected!");
        

        handle_client(stream, &mut map)?;
    }
    Ok(())
}

fn handle_client(mut stream: TcpStream, map: &mut HashMap<String, u32>) -> std::io::Result<()> {
    
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut input = String::new();

    while reader.read_line(&mut input)? > 0 {
        let trimmed_input = input.trim();
        
        if trimmed_input.is_empty() {
            input.clear();
            continue;
        }

        
        let response = if let Some(my_command) = parse_input(trimmed_input) {
            match my_command {
                Functions::SET(name, number) => set(map, name, number),
                Functions::GET(name)         => get(map, name),
                Functions::DELETE(name)      => delete(map, name),
            }
        } else {
            String::from("Invalid command format.\n")
        };

        
        stream.write_all(response.as_bytes())?;
        
        input.clear();
    }
    
    println!("Client disconnected.");
    Ok(())
}


fn parse_input(input: &str) -> Option<Functions> {
    let mut text = input.split_whitespace();
    let command = text.next();
    let name = text.next();
    let number = text.next();

    match (command, name, number) {
        (Some("SET"), Some(id_name), Some(num_str)) => {
            match num_str.parse::<u32>() {
                Ok(parsed_num) => Some(Functions::SET(id_name.to_string(), parsed_num)),
                Err(_) => None,
            }
        }
        (Some("GET"), Some(id_name), _) => Some(Functions::GET(id_name.to_string())),
        (Some("DELETE"), Some(id_name), _) => Some(Functions::DELETE(id_name.to_string())),
        _ => None,
    }
}


fn set(map: &mut HashMap<String, u32>, name: String, number: u32) -> String {
    map.insert(name.clone(), number);
    format!("{} assigned to locker {}\n", name, number)
}

fn get(map: &HashMap<String, u32>, name: String) -> String {
    if let Some(number) = map.get(&name) {
        format!("ID: {}\n", number)
    } else {
        format!("{} is not in the room\n", name)
    }
}

fn delete(map: &mut HashMap<String, u32>, name: String) -> String {
    if let Some(number) = map.remove(&name) {
        format!("Removed {} from locker {}\n", name, number)
    } else {
        format!("{} is not in the room\n", name)
    }
}

enum Functions {
    SET(String, u32),
    GET(String),
    DELETE(String),
}