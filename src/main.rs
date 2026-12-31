mod dependencies;
mod token;
mod scanner;

use crate::scanner::*;

fn main()
{
    let mut scanner = Scanner::init("2 + 2");
    match scanner.scan_tokens()
    {
        Err(err) => println!("{err:?}"),
        Ok(tokens) =>
        {
            for token in tokens.into_iter()
            {
                println!("{token:?}");
            }
        }
    }
}
