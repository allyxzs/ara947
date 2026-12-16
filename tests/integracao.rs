use ara947::core::*;
use ara947::grafico::grafico_svg;
use ara947::servidor::{atender, consultar_json, demo_json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn rng_e_laplace_deterministicos() {
    let mut a = Rng::new(947);
    let mut b = Rng::new(947);
    for _ in 0..20 {
        assert_eq!(laplace(&mut a, 2.0), laplace(&mut b, 2.0));
    }
    // Média do ruído perto de zero em muitas amostras (seed fixa).
    let mut rng = Rng::new(12345);
    let media: f64 = (0..4000).map(|_| laplace(&mut rng, 1.0)).sum::<f64>() / 4000.0;
    assert!(media.abs() < 0.1, "média do ruído: {media}");
}

#[test]
fn orcamento_recusa_estouro_e_epsilon_invalido() {
    let mut orc = Orcamento::new(1.0).unwrap();
    assert!(orc.gastar(0.6).is_ok());
    assert!(orc.gastar(0.5).is_err());
    assert!(orc.gastar(0.0).is_err());
    assert!(orc.gastar(0.4).is_ok());
    assert!(Orcamento::new(0.0).is_err());
}

#[test]
fn sensibilidades_e_clamp() {
    let dados = vec![10.0, 20.0, 10_000.0]; // o gigante é limitado ao teto
    let mut orc = Orcamento::new(10.0).unwrap();
    let mut rng = Rng::new(7);
    let soma = consulta_soma(&dados, 100.0, 1.0, &mut orc, &mut rng).unwrap();
    assert_eq!(soma.valor_real, 130.0);
    assert_eq!(soma.sensibilidade, 100.0);
    let media = consulta_media(&dados, 100.0, 1.0, &mut orc, &mut rng).unwrap();
    assert!((media.sensibilidade - 100.0 / 3.0).abs() < 1e-9);
    let contagem = consulta_contagem(40, 0.5, &mut orc, &mut rng).unwrap();
    assert_eq!(contagem.sensibilidade, 1.0);
    assert_eq!(contagem.escala_ruido, 2.0);
}

#[test]
fn demo_deterministica_com_recusa_e_um_individuo() {
    let d1 = resultado_demo();
    let d2 = resultado_demo();
    assert_eq!(d1.n, 400);
    assert_eq!(d1.respostas.len(), 3);
    for (a, b) in d1.respostas.iter().zip(&d2.respostas) {
        assert_eq!(a.valor_publicado, b.valor_publicado);
    }
    assert!(d1.recusada.contains("insuficiente"));
    assert_eq!(d1.epsilon_gasto, 1.5);
    // Tirar uma pessoa muda a média menos que a escala do ruído da média.
    assert!(d1.diferenca_um_individuo < d1.respostas[1].escala_ruido);
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("contagem"));
}

#[test]
fn consultar_json_respeita_tipo_e_orcamento() {
    let ok = consultar_json(r#"{"tipo":"media","epsilon":0.5,"valores":[10,20,30]}"#).unwrap();
    assert!(ok.contains("\"tipo\":\"media\""));
    assert!(consultar_json(r#"{"tipo":"media","epsilon":3.0,"epsilon_total":2.0}"#).is_err());
    assert!(consultar_json(r#"{"tipo":"mediana","epsilon":0.5}"#).is_err());
    assert!(demo_json().contains("\"agente\":\"ara947\""));
}

fn pedir(pedido: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        atender(stream);
    });
    let mut cliente = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    cliente.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    cliente.read_to_string(&mut resposta).unwrap();
    handle.join().unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let health = pedir("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"ok\":true"));
    assert!(health.contains("\"porta\":9470"));
    let demo = pedir("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("recusada"));
    let corpo = r#"{"tipo":"contagem","epsilon":0.5}"#;
    let post = pedir(&format!(
        "POST /api/consultar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    ));
    assert!(post.contains("\"tipo\":\"contagem\""), "{post}");
    let pagina = pedir("GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Véu sobre a Multidão"));
    assert!(pagina.contains("SIMULAÇÃO ROTULADA"));
    assert!(pedir("GET /nada HTTP/1.1\r\nHost: x\r\n\r\n").contains("404"));
}
