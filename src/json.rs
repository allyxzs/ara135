//! JSON mínimo (só stdlib): escapar texto e ler campos simples.

pub fn texto(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    saida.push('"');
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
    saida.push('"');
    saida
}

/// Lê um campo string de um objeto JSON plano: {"campo":"valor"}.
pub fn campo_texto(json: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let pos = json.find(&chave)? + chave.len();
    let resto = json[pos..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut valor = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(valor),
            '\\' => match chars.next()? {
                'n' => valor.push('\n'),
                't' => valor.push('\t'),
                'r' => valor.push('\r'),
                outro => valor.push(outro),
            },
            c => valor.push(c),
        }
    }
    None
}

/// Lê um campo numérico inteiro de um objeto JSON plano.
pub fn campo_numero(json: &str, campo: &str) -> Option<i64> {
    let chave = format!("\"{campo}\"");
    let pos = json.find(&chave)? + chave.len();
    let resto = json[pos..].trim_start().strip_prefix(':')?.trim_start();
    let digitos: String = resto
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digitos.parse().ok()
}
