//! JSON mínimo (parser + escape) só com a biblioteca padrão.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(campos) => campos.iter().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn como_lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes.get(self.pos).copied().ok_or_else(|| "fim inesperado".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{}'", b as char))
        }
    }
    fn literal(&mut self, texto: &str, valor: Valor) -> Result<Valor, String> {
        self.espacos();
        if self.bytes[self.pos..].starts_with(texto.as_bytes()) {
            self.pos += texto.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido, esperava {texto}"))
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut saida = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(saida),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => saida.push('"'),
                        b'\\' => saida.push('\\'),
                        b'/' => saida.push('/'),
                        b'n' => saida.push('\n'),
                        b'r' => saida.push('\r'),
                        b't' => saida.push('\t'),
                        b'b' => saida.push('\u{0008}'),
                        b'f' => saida.push('\u{000c}'),
                        b'u' => {
                            let hex = self.bytes.get(self.pos..self.pos + 4).ok_or("\\u incompleto")?;
                            let hex = std::str::from_utf8(hex).map_err(|_| "\\u inválido")?;
                            let codigo = u32::from_str_radix(hex, 16).map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            saida.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido".to_string()),
                    }
                }
                _ => {
                    // reconstrói o caractere UTF-8 a partir do primeiro byte
                    let inicio = self.pos - 1;
                    let resto = &self.bytes[inicio..];
                    let s = std::str::from_utf8(resto).unwrap_or("");
                    let c = s.chars().next().ok_or("UTF-8 inválido")?;
                    saida.push(c);
                    self.pos = inicio + c.len_utf8();
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        self.espacos();
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos]).map_err(|_| "número inválido")?;
        trecho.parse::<f64>().map(Valor::Numero).map_err(|_| "número inválido".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut campos = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(campos));
                }
                loop {
                    let chave = self.texto()?;
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    campos.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(campos));
                        }
                        _ => return Err("objeto malformado".to_string()),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err("lista malformada".to_string()),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Valor, String> {
    let mut parser = Parser { bytes: entrada.as_bytes(), pos: 0 };
    let valor = parser.valor()?;
    parser.espacos();
    if parser.pos != parser.bytes.len() {
        return Err("conteúdo extra após o JSON".to_string());
    }
    Ok(valor)
}
