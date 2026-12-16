//! ARA 947 — Privacidade Diferencial (simulação rotulada).
//! Consultas agregadas sobre dados fictícios com ruído de Laplace de seed
//! fixa e orçamento de privacidade épsilon com composição sequencial.
//! Modelo didático: não é uma implementação auditada de DP.

/// Gerador determinístico xorshift64* — mesma seed, mesmo ruído.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniforme em (-0.5, 0.5), nunca nas pontas (log seguro).
    pub fn uniforme_centrado(&mut self) -> f64 {
        let v = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64; // [0,1)
        v - 0.5 + f64::EPSILON
    }
}

/// Ruído de Laplace(0, escala) por inversão da CDF.
pub fn laplace(rng: &mut Rng, escala: f64) -> f64 {
    let u = rng.uniforme_centrado();
    -escala * u.signum() * (1.0 - 2.0 * u.abs()).ln()
}

/// Orçamento de privacidade: cada consulta gasta épsilon; estourou, recusa.
#[derive(Debug, Clone)]
pub struct Orcamento {
    pub total: f64,
    pub gasto: f64,
}
impl Orcamento {
    pub fn new(total: f64) -> Result<Self, String> {
        if total <= 0.0 {
            return Err("epsilon total deve ser positivo".into());
        }
        Ok(Orcamento { total, gasto: 0.0 })
    }
    pub fn restante(&self) -> f64 {
        self.total - self.gasto
    }
    pub fn gastar(&mut self, epsilon: f64) -> Result<(), String> {
        if epsilon <= 0.0 {
            return Err("epsilon da consulta deve ser positivo".into());
        }
        if epsilon > self.restante() + 1e-12 {
            return Err(format!(
                "orçamento de privacidade insuficiente: restam {:.2}, consulta pede {:.2}",
                self.restante(),
                epsilon
            ));
        }
        self.gasto += epsilon;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Resposta {
    pub tipo: String,
    pub valor_real: f64,
    pub ruido: f64,
    pub valor_publicado: f64,
    pub epsilon: f64,
    pub sensibilidade: f64,
    pub escala_ruido: f64,
}

/// Limita cada valor a [min, max] — é o que torna a sensibilidade finita.
pub fn clamp_dados(dados: &[f64], min: f64, max: f64) -> Vec<f64> {
    dados.iter().map(|v| v.clamp(min, max)).collect()
}

fn responder(tipo: &str, real: f64, sensibilidade: f64, epsilon: f64, rng: &mut Rng) -> Resposta {
    let escala = sensibilidade / epsilon;
    let ruido = laplace(rng, escala);
    Resposta {
        tipo: tipo.to_string(),
        valor_real: real,
        ruido,
        valor_publicado: real + ruido,
        epsilon,
        sensibilidade,
        escala_ruido: escala,
    }
}

/// Contagem: sensibilidade 1 (um indivíduo muda a contagem em no máximo 1).
pub fn consulta_contagem(n: usize, epsilon: f64, orc: &mut Orcamento, rng: &mut Rng) -> Result<Resposta, String> {
    orc.gastar(epsilon)?;
    Ok(responder("contagem", n as f64, 1.0, epsilon, rng))
}

/// Soma com clamp em [0, teto]: sensibilidade = teto.
pub fn consulta_soma(dados: &[f64], teto: f64, epsilon: f64, orc: &mut Orcamento, rng: &mut Rng) -> Result<Resposta, String> {
    if dados.is_empty() {
        return Err("sem dados".into());
    }
    orc.gastar(epsilon)?;
    let soma: f64 = clamp_dados(dados, 0.0, teto).iter().sum();
    Ok(responder("soma", soma, teto, epsilon, rng))
}

/// Média com clamp em [0, teto]: sensibilidade = teto / n.
pub fn consulta_media(dados: &[f64], teto: f64, epsilon: f64, orc: &mut Orcamento, rng: &mut Rng) -> Result<Resposta, String> {
    if dados.is_empty() {
        return Err("sem dados".into());
    }
    orc.gastar(epsilon)?;
    let limpos = clamp_dados(dados, 0.0, teto);
    let media = limpos.iter().sum::<f64>() / limpos.len() as f64;
    Ok(responder("media", media, teto / limpos.len() as f64, epsilon, rng))
}

/// Idades fictícias fixas de 400 pessoas inventadas (18–79).
pub fn dados_demo() -> Vec<f64> {
    (0..400).map(|i| 18.0 + ((i * 37 + 11) % 62) as f64).collect()
}

#[derive(Debug, Clone)]
pub struct Demo {
    pub n: usize,
    pub respostas: Vec<Resposta>,
    pub recusada: String,
    pub epsilon_total: f64,
    pub epsilon_gasto: f64,
    pub media_com_todos: f64,
    pub media_sem_um: f64,
    pub diferenca_um_individuo: f64,
}

pub fn resultado_demo() -> Demo {
    let dados = dados_demo();
    let mut orc = Orcamento::new(2.0).unwrap();
    let mut rng = Rng::new(947);
    let respostas = vec![
        consulta_contagem(dados.len(), 0.5, &mut orc, &mut rng).unwrap(),
        consulta_media(&dados, 100.0, 0.5, &mut orc, &mut rng).unwrap(),
        consulta_soma(&dados, 100.0, 0.5, &mut orc, &mut rng).unwrap(),
    ];
    // Quarta consulta de 1.0 não cabe: restam 0.5.
    let recusada = consulta_media(&dados, 100.0, 1.0, &mut orc, &mut rng).unwrap_err();
    let media_com = dados.iter().sum::<f64>() / dados.len() as f64;
    let sem_um = &dados[1..];
    let media_sem = sem_um.iter().sum::<f64>() / sem_um.len() as f64;
    Demo {
        n: dados.len(),
        respostas,
        recusada,
        epsilon_total: orc.total,
        epsilon_gasto: orc.gasto,
        media_com_todos: media_com,
        media_sem_um: media_sem,
        diferenca_um_individuo: (media_com - media_sem).abs(),
    }
}
