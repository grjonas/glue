use crate::dependencies::*;
use crate::token::*;

pub struct Scanner
{
    text    : String  ,
    current : usize   , // The current index into init
    position: Position, // Used for specifying positions for tokens and such
}

pub enum ScannerResult<T>
{
    Ok(T),
    Recoverable,
    Irrecoverable(ScannerError)
}

#[derive(Debug)]
pub enum ScannerError
{
    StringIsNonTerminating(Position),
    ExpectedCharacter(Position, String), // the string is either format "'a'", or something like
                                         // "digit", etc. There's room for creativity.
    FailedToScanToken,
    Unknown,
}

#[macro_export]
macro_rules! scan_keyword_helper
{
    ( $( $x:expr),* ) =>
    {
        $(
            match $x
            {
                Some(ok) => return ScannerResult::Ok(ok),
                _ => {}
            }
        )*
    }
}

#[macro_export]
macro_rules! convert_identifier_to_keywords
{
    ( $( $x:expr),* ) =>
    {
        $(
            match $x
            {
                Some(ok) => return Some(ok),
                _ => {}
            }
        )*
    }
}

#[macro_export]
macro_rules! monadic
{
    ( $( $x:expr),* ) =>
    {
        $(
            match $x
            {
                Some(ok) => return Some(ok),
                _ => {}
            }
        )*
    }
}

impl Scanner
{
    pub fn init(text: &str) -> Self
    {
        Scanner
        {
            text : String::from(text),
            current: 0,
            position: Position { column: 0, line: 0},
        }
    }

    fn is_at_end(&self) -> bool
    {
        match self.get_current_char()
        {
            Some(c) => c == '\0',
            _ => false,
        }
    }

    fn peek_char(&self) -> Option<char>
    {
        if self.is_at_end()
        {
            return None;
        }

        return self.get_current_char();
    }

    fn consume_char(&mut self) -> Option<char>
    {
        let char = self.peek_char()?;

        if is_char_newline(char)
        {
            self.position.line   += 1;
            self.position.column  = 0;
        }
        else
        {
            self.position.column += 1;
        }

        self.current += 1;
        return Some(char);
    }

    fn accept_char(&mut self, acceptable: char) -> bool
    {
        if let Some(peeked) = self.peek_char()
           && peeked == acceptable
        {
            self.consume_char();
            return true;
        }

        return false;
    }

    fn peek_str(&self, length: usize) -> Option<String>
    {
        // let peeked = (&self.text[self.current..self.current + length]).to_string();
        let peeked = &self.text[self.current..];

        if peeked.len() < length
        {
            return None;
        }

        let peeked = peeked[..length].to_string();
    
        if peeked.len() != length
        {
            return None;
        }

        return Some(peeked);
    }

    fn consume_str(&mut self, length: usize) -> Option<String>
    {
        let peeked = self.peek_str(length)?;

        for _ in 0..length
        {
            self.consume_char();
        }

        return Some(peeked);
    }

    fn accept_str(&mut self, acceptable: &str) -> bool
    {
        let length = acceptable.len();

        let Some(peeked) = self.peek_str(length) else
        {
            return false;
        };

        if peeked != acceptable
        {
            return false;
        }

        self.consume_str(length);
        return true;
    }

    fn consume_until_inclusive(&mut self, predicate: impl Fn(char) -> bool) -> String
    {
        let mut builder: String = String::from("");

        while let Some(peeked) = self.peek_char()
        {
            self.consume_char();
            builder.push(peeked);

            if predicate(peeked)
            {
                break;
            }
        }

        return builder;
    }

    fn consume_until_exclusive(&mut self, predicate: impl Fn(char) -> bool) -> String
    {
        let mut builder: String = String::from("");

        while let Some(peeked) = self.peek_char()
        {
            if predicate(peeked)
            {
                break;
            }

            self.consume_char();
            builder.push(peeked);
        }

        return builder;
    }

    fn scan_str(&mut self) -> ScannerResult<Token>
    {
        if !self.accept_char('"')
        {
            return ScannerResult::Recoverable;
        };

        let start = self.position.clone();
        let mut is_escaping = false;
        let mut charr;
        let mut string = String::from("");

        loop
        {
            let Some(peeked) = self.peek_char() else
            {
                let err = ScannerError::StringIsNonTerminating(start);

                return ScannerResult::Irrecoverable(err);
            };

            charr = peeked;

            self.consume_char();

            if peeked == '\\'
            {
                is_escaping = !is_escaping;
            }

            if charr == '"' && !is_escaping
            {
                break;
            }

            string.push(charr);
        }

        let token = Token
        {
            span: Span
            {
                start,
                end  : self.position.clone(),
            },
            info: TokenInfo::String(string)
        };

        return ScannerResult::Ok(token);
    }

    fn scan_numeric(&mut self) -> ScannerResult<Token>
    {
        let start = self.position.clone();
        let not_digit = |c| !is_digit(c);

        match self.peek_char()
        {
            Some(peeked) => if not_digit(peeked)
            {
                return ScannerResult::Recoverable;
            },
            None => return ScannerResult::Recoverable
        }

        let whole = self.consume_until_exclusive(not_digit);

        if let Some(peeked) = self.peek_char() && peeked == '.'
        {
            // TODO: Possibly off by one error. Also, not sure if this is optimised away.
            let err = ScannerError::ExpectedCharacter(self.position.clone(), String::from("digit"));

            match self.peek_char()
            {
                Some(peeked) => if not_digit(peeked)
                {
                    return ScannerResult::Irrecoverable(err);
                },
                None => return ScannerResult::Irrecoverable(err)
            }

            let fraction = self.consume_until_exclusive(not_digit);

            let number = format!("{whole}.{fraction}");

            let Ok(number) = number.parse() else
            {
                panic!("Number should be easilty parseable at this point.");
            };

            let token = Token
            {
                span: Span
                {
                    start,
                    end  : self.position.clone()
                },
                info: TokenInfo::Number(number)
            };

            return ScannerResult::Ok(token);
        }
        else
        {
            let integer = whole;

            let Ok(integer) = integer.parse() else
            {
                panic!("Number should be easilty parseable at this point.");
            };

            let token = Token
            {
                span: Span
                {
                    start,
                    end  : self.position.clone()
                },
                info: TokenInfo::Integer(integer)
            };

            return ScannerResult::Ok(token);
        }
    }

    fn scan_identifier(&mut self) -> Option<Token>
    {
        let start = self.position.clone();
        let mut identifier = String::from("");

        let Some(identifier_start) = self.peek_char() else
        {
            return None;
        };

        if !is_identifier_start(identifier_start)
        {
            return None;
        }

        self.consume_char();

        let identifier_middle = self.consume_until_exclusive(|c| !is_identifier_middle(c));

        let identifier_end = match self.peek_char()
        {
            Some(peeked) => peeked.to_string(),
            None => "".to_string()
        };

        let identifier =
            format!("{identifier_start}{identifier_middle}{identifier_end}");

        let token = Token
        {
            span: Span
            {
                start,
                end  : self.position.clone()
            },
            info: TokenInfo::Identifier(identifier)
        };

        return Some(token);
    }

    fn scan_keyword(&mut self, keyword: &str, info: TokenInfo) -> Option<Token>
    {
        let start = self.position.clone();
        
        if self.accept_str(keyword)
        {
            let end = self.position.clone();

            let token = Token
            {
                span: Span
                {
                    start,
                    end
                },
                info
            };

            return Some(token);
        }

        return None;
    }

    fn scan_keywords(&mut self) -> Option<Token>
    {
        monadic!
        (
            self.scan_keyword("!=", TokenInfo::BangEqual       ),
            self.scan_keyword("<=", TokenInfo::LessEqual       ),
            self.scan_keyword(">=", TokenInfo::GreaterEqual    ),
            self.scan_keyword("%" , TokenInfo::Percent         ),
            self.scan_keyword("-" , TokenInfo::Minus           ),
            self.scan_keyword("+" , TokenInfo::Plus            ),
            self.scan_keyword("*" , TokenInfo::Star            ),
            self.scan_keyword("/" , TokenInfo::Slash           ),
            self.scan_keyword("=" , TokenInfo::Equal           ),
            self.scan_keyword("<" , TokenInfo::Less            ),
            self.scan_keyword(">" , TokenInfo::Greater         ),
            self.scan_keyword(":" , TokenInfo::Colon           ),
            self.scan_keyword("(" , TokenInfo::LeftParen       ),
            self.scan_keyword(")" , TokenInfo::RightParen      ),
            self.scan_keyword("," , TokenInfo::Comma           )
        );

        return None;
    }

    fn convert_identifier_to_keyword
        (&self, identifier: &str, keyword_to_match: &str, token: Token) -> Option<Token>
    {
        if identifier == keyword_to_match
        {
            return Some(token);
        }

        return None;
    }

    fn convert_identifier_to_keywords
        (&self, token: Token) -> Option<Token>
    {
        monadic!
        (
        );

        return None;
    }

    fn scan_token(&mut self) -> ScannerResult<Token>
    {
        self.consume_until_exclusive(|c| !is_whitespace(c));

        // self.scan_comment();

        match self.scan_str()
        {
            ScannerResult::Irrecoverable(err)
                => return ScannerResult::Irrecoverable(err),
            ScannerResult::Ok(ok) => return ScannerResult::Ok(ok),
            _ => {}
        }

        match self.scan_numeric()
        {
            ScannerResult::Irrecoverable(err)
                => return ScannerResult::Irrecoverable(err),
            ScannerResult::Ok(ok) => return ScannerResult::Ok(ok),
            _ => {}
        }

        if let Some(mut identifier) = self.scan_identifier()
        {
            if let Some(new_identifier) = self.convert_identifier_to_keywords(identifier.clone())
            {
                identifier = new_identifier;
            }

            return ScannerResult::Ok(identifier);
        }

        if let Some(keyword) = self.scan_keywords()
        {
            return ScannerResult::Ok(keyword);
        }

        return ScannerResult::Recoverable;
    }

    fn remove_comments(tokens: Vec<Token>) -> Vec<Token>
    {
        let predicate = |token: &Token|
        {
            if let TokenInfo::Comment(_) = token.info
            {
                false
            }
            else
            {
                true
            }
        };

        return tokens
            .into_iter()
            .filter(predicate)
            .collect()
            ;
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, ScannerError>
    {
        self.current = 0;
        self.position = Position
        {
            column: 0,
            line  : 0
        };

        let mut tokens = vec![];

        loop
        {
            match self.scan_token()
            {
                ScannerResult::Ok(token)
                    => tokens.push(token),

                ScannerResult::Irrecoverable(err)
                    => return Err(err),

                ScannerResult::Recoverable
                    => return Ok(tokens)
            }
        }
    }

    fn get_current_char(&self) -> Option<char>
        { self.text.chars().nth(self.current) }
}

fn is_char_newline(c: char) -> bool
    { c == '\n' }

fn is_digit(c: char) -> bool
{
    match c
    {
        '0' => true,
        '1' => true,
        '2' => true,
        '3' => true,
        '4' => true,
        '5' => true,
        '6' => true,
        '7' => true,
        '8' => true,
        '9' => true,
        _ => false
    }
}

fn is_alpha(c: char) -> bool
    { c.is_alphabetic() }

fn is_whitespace(c: char) -> bool
    { c.is_whitespace() }

fn is_identifier_start(c: char) -> bool
    { is_alpha(c) || (c == '_') }

fn is_identifier_middle(c: char) -> bool
    { is_identifier_start(c) || is_digit(c) }

fn is_identifier_end(c: char) -> bool
    { is_identifier_middle(c) }

// bool scanner_is_at_end    (Scanner* scanner);
// bool scanner_peek_char    (Scanner* scanner, char* char_ref);
// bool scanner_consume_char (Scanner* scanner, char* char_ref);
// bool scanner_accept_char  (Scanner* scanner, char charr);
// bool scanner_expect_char  (Scanner* scanner, char charr);
// bool scanner_peek_str     (Scanner* scanner, int length, const char** str_ref);
// bool scanner_consume_str  (Scanner* scanner, int length, const char** str_ref);
// bool scanner_accept_str   (Scanner* scanner, int length, const char* str);
// bool scanner_expect_str   (Scanner* scanner, int length, const char* str);
// void scanner_consume_until_inclusive(Scanner* scanner, bool (*predicate)(char));
// void scanner_consume_until_exclusive(Scanner* scanner, bool (*predicate)(char));
//
// void scanner_add_token(Scanner* scanner, Token token);
// Token scanner_create_init_token(Scanner* scanner, TokenType);
//
// ScannerResult scanner_scan_comment    (Scanner* scanner, Token* token_ref);
// ScannerResult scanner_scan_str        (Scanner* scanner, Token* token_ref);
// ScannerResult scanner_scan_number     (Scanner* scanner, Token* token_ref);
// ScannerResult scanner_scan_identifier (Scanner* scanner, Token* token_ref);
// ScannerResult scanner_scan_keyword    (Scanner* scanner, const char* keyword, TokenType token_type, Token* token_ref);
// ScannerResult scanner_scan_keywords   (Scanner* scanner, Token* token_ref);
// bool scanner_convert_identifier_to_keyword  (Scanner* scanner, const char* keyword, TokenType token_type, Token* token_ref);
// bool scanner_convert_identifier_to_keywords (Scanner* scanner, Token* token_ref);
//
// ScannerResult scanner_scan_token      (Scanner* scanner, Token* token_ref);
//
// bool scanner_scan_tokens(Scanner* scanner);
//
// bool is_char_newline (char charr);
// bool is_digit        (char charr);
// bool not_digit       (char charr);
// bool is_alpha        (char charr);
// bool is_whitespace   (char charr);
// bool not_whitespace  (char charr);
// bool is_identifier_start   (char charr);
// bool is_identifier_middle  (char charr);
// bool not_identifier_middle (char charr);
// bool is_identifier_end     (char charr);
