//! grafico.svg gerado pelo próprio código (determinístico).

use crate::nucleo;

pub fn grafico_svg() -> String {
    let areas = nucleo::areas();
    let maior = areas.iter().map(|(_, n)| *n).max().unwrap_or(1);
    let cores = ["#38bdf8", "#4ade80", "#fbbf24", "#fb7185", "#a78bfa"];
    let mut p = vec![
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"860\" height=\"460\" \
         viewBox=\"0 0 860 460\" role=\"img\" aria-label=\"Conceitos por área\">"
            .to_string(),
        "<rect width=\"860\" height=\"460\" fill=\"#0b1226\"/>".into(),
        "<text x=\"48\" y=\"56\" font-family=\"sans-serif\" font-size=\"27\" \
         font-weight=\"bold\" fill=\"#eef4ff\">Ensino para Crianças — conceitos por área</text>"
            .into(),
        format!(
            "<text x=\"48\" y=\"86\" font-family=\"sans-serif\" font-size=\"16\" \
             fill=\"#9db4d8\">ARA 135 · {} conceitos · 3 camadas por idade · {} perguntas de quiz</text>",
            nucleo::CONCEITOS.len(),
            nucleo::total_perguntas_quiz()
        ),
    ];
    for (i, (area, n)) in areas.iter().enumerate() {
        let y = 130 + i * 56;
        let w = n * 430 / maior;
        p.push(format!(
            "<text x=\"48\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#dbeafe\">{}</text>",
            y + 24, area
        ));
        p.push(format!(
            "<rect x=\"220\" y=\"{y}\" width=\"430\" height=\"32\" rx=\"16\" fill=\"#1b2745\"/>"
        ));
        p.push(format!(
            "<rect x=\"220\" y=\"{y}\" width=\"{w}\" height=\"32\" rx=\"16\" fill=\"{}\"/>",
            cores[i % cores.len()]
        ));
        p.push(format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" \
             font-weight=\"bold\" fill=\"#eef4ff\">{n}</text>",
            238 + w,
            y + 24
        ));
    }
    p.push(
        "<text x=\"48\" y=\"438\" font-family=\"sans-serif\" font-size=\"13\" \
         fill=\"#7d93b8\">Gerado localmente pelo comando grafico · nenhum dado sai da máquina</text>"
            .into(),
    );
    p.push("</svg>".into());
    p.push(String::new());
    p.join("\n")
}
