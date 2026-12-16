//! Extração mínima de campos JSON (sem crates): números e strings simples.

pub fn numero(texto: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{chave}\"");
    let pos = texto.find(&padrao)? + padrao.len();
    let resto = texto[pos..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '.' | 'e' | 'E' | '+')))?;
    resto[..fim].parse().ok()
}

pub fn texto_campo<'a>(texto: &'a str, chave: &str) -> Option<&'a str> {
    let padrao = format!("\"{chave}\"");
    let pos = texto.find(&padrao)? + padrao.len();
    let resto = texto[pos..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let fim = resto.find('"')?;
    Some(&resto[..fim])
}

/// Lista de números de "valores": [ ... ] (ou do primeiro array do texto).
pub fn lista_numeros(texto: &str) -> Vec<f64> {
    let Some(inicio) = texto.find('[') else { return vec![] };
    let Some(fim) = texto[inicio..].find(']') else { return vec![] };
    texto[inicio + 1..inicio + fim]
        .split(',')
        .filter_map(|s| s.trim().parse::<f64>().ok())
        .collect()
}

pub fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
