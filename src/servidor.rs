use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::core::{consulta_contagem, consulta_media, consulta_soma, dados_demo, resultado_demo, Orcamento, Resposta, Rng};
use crate::json;
use crate::web::PAGINA_HTML;

pub const PORTA_PADRAO: u16 = 9470;
pub const ROTULO: &str = "simulação rotulada — dados fictícios, modelo didático de privacidade diferencial";

fn resposta_json(r: &Resposta) -> String {
    format!(
        "{{\"tipo\":\"{}\",\"valor_real\":{:.4},\"ruido\":{:.4},\"valor_publicado\":{:.4},\"epsilon\":{},\"sensibilidade\":{:.4},\"escala_ruido\":{:.4}}}",
        r.tipo, r.valor_real, r.ruido, r.valor_publicado, r.epsilon, r.sensibilidade, r.escala_ruido
    )
}

pub fn demo_json() -> String {
    let d = resultado_demo();
    let respostas: Vec<String> = d.respostas.iter().map(resposta_json).collect();
    format!(
        "{{\"agente\":\"ara947\",\"rotulo\":\"{}\",\"data_referencia\":\"2026-12-16\",\"n\":{},\"respostas\":[{}],\"recusada\":\"{}\",\"epsilon_total\":{},\"epsilon_gasto\":{},\"media_com_todos\":{:.4},\"media_sem_um\":{:.4},\"diferenca_um_individuo\":{:.4}}}",
        ROTULO, d.n, respostas.join(","), json::escapar(&d.recusada),
        d.epsilon_total, d.epsilon_gasto, d.media_com_todos, d.media_sem_um, d.diferenca_um_individuo
    )
}

pub fn consultar_json(corpo: &str) -> Result<String, String> {
    let tipo = json::texto_campo(corpo, "tipo").unwrap_or("media");
    let epsilon = json::numero(corpo, "epsilon").unwrap_or(0.5);
    let epsilon_total = json::numero(corpo, "epsilon_total").unwrap_or(2.0);
    let teto = json::numero(corpo, "teto").unwrap_or(100.0);
    let valores = json::lista_numeros(corpo);
    let dados = if valores.is_empty() { dados_demo() } else { valores };
    let mut orc = Orcamento::new(epsilon_total)?;
    let mut rng = Rng::new(947);
    let r = match tipo {
        "contagem" => consulta_contagem(dados.len(), epsilon, &mut orc, &mut rng)?,
        "soma" => consulta_soma(&dados, teto, epsilon, &mut orc, &mut rng)?,
        "media" => consulta_media(&dados, teto, epsilon, &mut orc, &mut rng)?,
        outro => return Err(format!("tipo de consulta desconhecido: {outro} (use contagem, soma ou media)")),
    };
    Ok(format!(
        "{{\"rotulo\":\"{}\",\"n\":{},\"epsilon_gasto\":{},\"epsilon_restante\":{:.4},\"resposta\":{},\"tipo\":\"{}\",\"valor_publicado\":{:.4},\"epsilon\":{},\"escala_ruido\":{:.4}}}",
        ROTULO, dados.len(), orc.gasto, orc.restante(), resposta_json(&r), r.tipo, r.valor_publicado, r.epsilon, r.escala_ruido
    ))
}

fn enviar(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let cab = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len()
    );
    let _ = stream.write_all(cab.as_bytes());
    let _ = stream.write_all(corpo.as_bytes());
}

pub fn atender(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let lidos = stream.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let rota = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => enviar(&mut stream, "200 OK", "text/html", PAGINA_HTML),
        ("GET", "/api/health") => enviar(&mut stream, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara947\",\"nome\":\"Privacidade Diferencial\",\"porta\":{PORTA_PADRAO}}}")),
        ("GET", "/api/demo") => enviar(&mut stream, "200 OK", "application/json", &demo_json()),
        ("POST", "/api/consultar") => match consultar_json(corpo) {
            Ok(j) => enviar(&mut stream, "200 OK", "application/json", &j),
            Err(e) => enviar(&mut stream, "400 Bad Request", "application/json",
                &format!("{{\"erro\":\"{}\"}}", json::escapar(&e))),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/consultar") =>
            enviar(&mut stream, "405 Method Not Allowed", "application/json", "{\"erro\":\"método não permitido\"}"),
        _ => enviar(&mut stream, "404 Not Found", "application/json", "{\"erro\":\"rota desconhecida\"}"),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 947 — véu sobre a multidão em http://127.0.0.1:{porta} (só nesta máquina)");
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
    Ok(())
}
