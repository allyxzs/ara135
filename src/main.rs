//! ARA 135 — Ensino para Crianças (CLI + servidor local 127.0.0.1:1350).

use ara135::{catalogo_json, conceito_json, demo_json, demo_texto, grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const PORTA: u16 = 1350;
const VERSAO: &str = "1.0.0";

const AJUDA: &str = "\
ARA 135 Ensino para Crianças — conceitos difíceis explicados para os pequenos.

Uso: ara135 <comando> [opções]

Comandos:
  demo                          demonstração offline determinística
  lista                         catálogo de conceitos (JSON)
  explicar CONCEITO --idade N   explicação em camada por idade + quiz
  conceito ARQUIVO.json         lê {conceito, idade} e explica
  grafico [ARQUIVO]             gera o grafico.svg (stdout se nenhum arquivo)
  serve [--porta N]             interface web em 127.0.0.1:1350
  --version / --help

Conceitos: gravidade, fotossintese, fracoes, ciclo-da-agua, eletricidade,
vulcoes, sistema-solar, corpo-humano. Idades de 3 a 14 anos.
Tudo local: nenhum dado sai da máquina; atividades sempre com um adulto.
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|j| j[0] == nome).map(|j| j[1].clone())
}

fn explicar_texto(id: &str, idade: u32) -> Result<String, String> {
    let c = nucleo::buscar(id)
        .ok_or_else(|| format!("conceito desconhecido: {id} (rode `ara135 lista`)"))?;
    let indice = nucleo::camada_para_idade(idade)?;
    let camada = &c.camadas[indice];
    let mut linhas = vec![
        format!("{} ({}) — camada {}", c.nome, c.area, camada.faixa),
        camada.explicacao.to_string(),
        format!("Analogia: {}", camada.analogia),
        format!("Exemplo: {}", camada.exemplo),
        format!("Curiosidade: {}", c.curiosidade),
        format!("Atividade segura: {}", c.atividade),
        String::new(),
        "Quiz:".to_string(),
    ];
    for (i, q) in c.quiz.iter().enumerate() {
        linhas.push(format!(" {}. {}", i + 1, q.pergunta));
        for (j, o) in q.opcoes.iter().enumerate() {
            linhas.push(format!("    {}) {}", ["a", "b", "c"][j], o));
        }
        linhas.push(format!("    → resposta: {}", q.opcoes[q.correta]));
    }
    Ok(linhas.join("\n"))
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {tipo}; charset=utf-8\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 16384];
    let n = match fluxo.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    let corpo = pedido
        .split_once("\r\n\r\n")
        .map(|(_, c)| c.to_string())
        .unwrap_or_default();
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara135\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut fluxo, "200 OK", "application/json", &demo_json())
        }
        ("GET", "/api/conceitos") => {
            responder(&mut fluxo, "200 OK", "application/json", &catalogo_json())
        }
        ("POST", "/api/explicar") => {
            let id = json::campo_texto(&corpo, "conceito").unwrap_or_default();
            let idade = json::campo_numero(&corpo, "idade").unwrap_or(8);
            let resultado = nucleo::buscar(&id)
                .ok_or_else(|| format!("conceito desconhecido: {id}"))
                .and_then(|c| {
                    if idade < 0 {
                        Err("idade inválida".to_string())
                    } else {
                        conceito_json(c, idade as u32)
                    }
                });
            match resultado {
                Ok(j) => responder(&mut fluxo, "200 OK", "application/json", &j),
                Err(e) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"erro\":{}}}", json::texto(&e)),
                ),
            }
        }
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 135 Ensino para Crianças em http://127.0.0.1:{porta}");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "--help" | "-h" | "ajuda" => println!("{AJUDA}"),
        "--version" | "-V" => println!("ara135 {VERSAO}"),
        "demo" => println!("{}", demo_texto()),
        "lista" => println!("{}", catalogo_json()),
        "explicar" => {
            let id = args.get(1).ok_or("informe o conceito")?;
            let idade: u32 = opcao(args, "--idade")
                .unwrap_or_else(|| "8".into())
                .parse()
                .map_err(|_| "idade precisa ser um número".to_string())?;
            println!("{}", explicar_texto(id, idade)?);
        }
        "conceito" => {
            let caminho = args.get(1).ok_or("informe o arquivo JSON")?;
            let conteudo = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))?;
            let id = json::campo_texto(&conteudo, "conceito")
                .ok_or("JSON precisa do campo conceito")?;
            let idade = json::campo_numero(&conteudo, "idade").unwrap_or(8);
            if idade < 0 {
                return Err("idade inválida".into());
            }
            println!("{}", explicar_texto(&id, idade as u32)?);
        }
        "grafico" => {
            let svg = grafico::grafico_svg();
            match args.get(1) {
                Some(caminho) => std::fs::write(caminho, svg)
                    .map_err(|e| format!("não escrevi {caminho}: {e}"))?,
                None => print!("{svg}"),
            }
        }
        "serve" => {
            let porta: u16 = opcao(args, "--porta")
                .unwrap_or_else(|| PORTA.to_string())
                .parse()
                .map_err(|_| "porta inválida".to_string())?;
            servir(porta)?;
        }
        outro => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
