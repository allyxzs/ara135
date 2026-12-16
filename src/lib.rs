//! ARA 135 — Ensino para Crianças (local, privado, sem crates).

pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

use nucleo::Conceito;

/// Serializa um conceito explicado para a idade pedida.
pub fn conceito_json(c: &Conceito, idade: u32) -> Result<String, String> {
    let indice = nucleo::camada_para_idade(idade)?;
    let camada = &c.camadas[indice];
    let quiz: Vec<String> = c
        .quiz
        .iter()
        .map(|q| {
            format!(
                "{{\"pergunta\":{},\"opcoes\":[{},{},{}],\"correta\":{},\"explicacao\":{}}}",
                json::texto(q.pergunta),
                json::texto(q.opcoes[0]),
                json::texto(q.opcoes[1]),
                json::texto(q.opcoes[2]),
                q.correta,
                json::texto(q.explicacao)
            )
        })
        .collect();
    Ok(format!(
        "{{\"id\":{},\"nome\":{},\"area\":{},\"cor\":{},\"idade\":{},\
         \"faixa\":{},\"explicacao\":{},\"analogia\":{},\"exemplo\":{},\
         \"curiosidade\":{},\"atividade\":{},\"quiz\":[{}]}}",
        json::texto(c.id),
        json::texto(c.nome),
        json::texto(c.area),
        json::texto(c.cor),
        idade,
        json::texto(camada.faixa),
        json::texto(camada.explicacao),
        json::texto(camada.analogia),
        json::texto(camada.exemplo),
        json::texto(c.curiosidade),
        json::texto(c.atividade),
        quiz.join(",")
    ))
}

pub fn catalogo_json() -> String {
    let itens: Vec<String> = nucleo::CONCEITOS
        .iter()
        .map(|c| {
            format!(
                "{{\"id\":{},\"nome\":{},\"area\":{},\"cor\":{}}}",
                json::texto(c.id),
                json::texto(c.nome),
                json::texto(c.area),
                json::texto(c.cor)
            )
        })
        .collect();
    format!("{{\"conceitos\":[{}]}}", itens.join(","))
}

pub fn demo_json() -> String {
    let c = nucleo::buscar("gravidade").expect("gravidade existe no catálogo");
    format!(
        "{{\"referencia\":{},\"catalogo\":{},\"exemplo\":{}}}",
        json::texto(nucleo::DATA_REFERENCIA),
        catalogo_json(),
        conceito_json(c, 8).expect("idade 8 é válida")
    )
}

pub fn demo_texto() -> String {
    let c = nucleo::buscar("gravidade").expect("gravidade existe no catálogo");
    let mut linhas = vec![
        format!(
            "ARA 135 Ensino para Crianças — demonstração offline (referência {})",
            nucleo::DATA_REFERENCIA
        ),
        format!(
            "Catálogo: {} conceitos · {} perguntas de quiz",
            nucleo::CONCEITOS.len(),
            nucleo::total_perguntas_quiz()
        ),
        String::new(),
        format!("== {} ({}) para 8 anos ==", c.nome, c.area),
    ];
    let camada = &c.camadas[1];
    linhas.push(camada.explicacao.to_string());
    linhas.push(format!("Analogia: {}", camada.analogia));
    linhas.push(format!("Exemplo: {}", camada.exemplo));
    linhas.push(format!("Curiosidade: {}", c.curiosidade));
    linhas.push(format!("Atividade segura: {}", c.atividade));
    linhas.push(String::new());
    linhas.push("Quiz:".into());
    for (i, q) in c.quiz.iter().enumerate() {
        linhas.push(format!(
            " {}. {} → {}",
            i + 1,
            q.pergunta,
            q.opcoes[q.correta]
        ));
    }
    linhas.join("\n")
}
