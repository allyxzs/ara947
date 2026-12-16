use ara947::core::resultado_demo;
use ara947::grafico::grafico_svg;
use ara947::servidor::{consultar_json, servir, PORTA_PADRAO};

const AJUDA: &str = "ARA 947 — Privacidade Diferencial (véu sobre a multidão)
Consultas agregadas sobre dados fictícios com ruído de Laplace
(seed fixa) e orçamento de privacidade épsilon. Simulação
rotulada e local; modelo didático, não é DP auditada.

Uso:
  ./bin/ara947 demo                     três consultas + uma recusada
  ./bin/ara947 consultar exemplo/consulta.json
                                        consulta JSON {tipo, epsilon, valores}
  ./bin/ara947 grafico [arquivo]        SVG real × publicado
  ./bin/ara947 serve [--porta N]        véu web em 127.0.0.1:9470
  ./bin/ara947 --version                versão
  ./bin/ara947 --help                   esta ajuda
";

fn imprimir_demo() {
    let d = resultado_demo();
    println!("ARA 947 — Privacidade Diferencial");
    println!("SIMULAÇÃO ROTULADA — {} idades fictícias, ruído de Laplace com seed fixa 947", d.n);
    for r in &d.respostas {
        println!(
            "  {:<9} real {:>8.2} → publicado {:>8.2}  (ruído {:+.2}, ε={:.1}, sensibilidade {:.2}, escala {:.2})",
            r.tipo, r.valor_real, r.valor_publicado, r.ruido, r.epsilon, r.sensibilidade, r.escala_ruido
        );
    }
    println!("Orçamento: gasto ε={:.1} de {:.1}", d.epsilon_gasto, d.epsilon_total);
    println!("Consulta extra de ε=1.0 recusada: {}", d.recusada);
    println!(
        "Um indivíduo a menos: média {:.2} → {:.2} (diferença de {:.2}, menor que o ruído típico)",
        d.media_com_todos, d.media_sem_um, d.diferenca_um_individuo
    );
    println!("Limite honesto: modelo didático; privacidade diferencial real exige análise formal.");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str());
    let resultado: Result<(), String> = (|| {
        match comando {
            None | Some("--help") | Some("-h") | Some("help") | Some("ajuda") => {
                print!("{AJUDA}");
                Ok(())
            }
            Some("--version") | Some("version") => {
                println!("ara947 1.0.0");
                Ok(())
            }
            Some("demo") => {
                imprimir_demo();
                Ok(())
            }
            Some("consultar") => {
                let arquivo = args.get(1).ok_or("uso: consultar arquivo.json")?;
                let corpo = std::fs::read_to_string(arquivo).map_err(|e| e.to_string())?;
                println!("{}", consultar_json(&corpo)?);
                Ok(())
            }
            Some("grafico") => {
                let svg = grafico_svg();
                match args.get(1) {
                    Some(arquivo) => std::fs::write(arquivo, svg).map_err(|e| e.to_string()),
                    None => {
                        print!("{svg}");
                        Ok(())
                    }
                }
            }
            Some("serve") => {
                let mut porta = PORTA_PADRAO;
                let mut i = 1;
                while i < args.len() {
                    if args[i] == "--porta" {
                        porta = args.get(i + 1).and_then(|s| s.parse().ok())
                            .ok_or("porta inválida")?;
                        i += 2;
                    } else {
                        return Err(format!("argumento desconhecido: {}", args[i]));
                    }
                }
                servir(porta).map_err(|e| e.to_string())
            }
            Some(outro) => Err(format!("comando desconhecido: {outro} (tente --help)")),
        }
    })();
    if let Err(e) = resultado {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}
