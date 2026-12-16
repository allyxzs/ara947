use crate::core::resultado_demo;

/// SVG determinístico: valor real × valor publicado com ruído, por consulta.
/// Cada consulta é normalizada pelo seu valor real (100 = real).
pub fn grafico_svg() -> String {
    let demo = resultado_demo();
    let (w, h, base, topo) = (920, 440, 350.0_f64, 90.0_f64);
    let mut p = vec![
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"),
        format!("<rect width=\"{w}\" height=\"{h}\" fill=\"#f6efe3\"/>"),
        "<text x=\"40\" y=\"46\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#4a3f35\">ARA 947 — real × publicado com ruído de Laplace</text>".into(),
        "<text x=\"40\" y=\"70\" font-family=\"monospace\" font-size=\"13\" fill=\"#8a7a68\">simulação rotulada · dados fictícios · barras em % do valor real · seed fixa 947</text>".into(),
        format!("<line x1=\"60\" y1=\"{base}\" x2=\"880\" y2=\"{base}\" stroke=\"#b09a7d\" stroke-width=\"2\"/>"),
    ];
    for (i, r) in demo.respostas.iter().enumerate() {
        let x = 130.0 + i as f64 * 260.0;
        let pct = 100.0 * r.valor_publicado / r.valor_real;
        let h_real = base - topo;
        let h_pub = (pct / 120.0) * (base - topo);
        p.push(format!("<rect x=\"{x:.0}\" y=\"{:.1}\" width=\"70\" height=\"{h_real:.1}\" fill=\"#cbb894\"/>", base - h_real));
        p.push(format!("<rect x=\"{:.0}\" y=\"{:.1}\" width=\"70\" height=\"{h_pub:.1}\" fill=\"#7a6a9e\"/>", x + 80.0, base - h_pub));
        p.push(format!("<text x=\"{:.0}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" fill=\"#4a3f35\">100%</text>", x + 35.0, base - h_real - 10.0));
        p.push(format!("<text x=\"{:.0}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" fill=\"#4a3f35\">{pct:.1}%</text>", x + 115.0, base - h_pub - 10.0));
        p.push(format!("<text x=\"{:.0}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#4a3f35\">{} (ε={:.1})</text>", x + 75.0, base + 26.0, r.tipo, r.epsilon));
    }
    p.push("<rect x=\"130\" y=\"392\" width=\"18\" height=\"12\" fill=\"#cbb894\"/><text x=\"156\" y=\"403\" font-family=\"monospace\" font-size=\"13\" fill=\"#4a3f35\">valor real (nunca publicado)</text>".into());
    p.push("<rect x=\"470\" y=\"392\" width=\"18\" height=\"12\" fill=\"#7a6a9e\"/><text x=\"496\" y=\"403\" font-family=\"monospace\" font-size=\"13\" fill=\"#4a3f35\">valor publicado com ruído</text>".into());
    p.push("</svg>".into());
    p.push(String::new());
    p.join("\n")
}
