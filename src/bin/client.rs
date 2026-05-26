use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    // 1. Connect to the server
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;
    println!("Connected to the server! Enter commands (SET, GET, DELETE):");


    let mut server_reader = BufReader::new(stream.try_clone()?);
    
    let mut user_input = String::new();
    let mut server_response = String::new();


    loop {
 
        print!("> ");
        io::stdout().flush()?; 


        user_input.clear();
        let bytes_read = io::stdin().read_line(&mut user_input)?;
        

        if bytes_read == 0 {
            break;
        }


        stream.write_all(user_input.as_bytes())?;


        server_response.clear();
        let response_bytes = server_reader.read_line(&mut server_response)?;
        
        if response_bytes == 0 {
            println!("Server disconnected.");
            break;
        }


        print!("{}", server_response);
    }

    Ok(())
}