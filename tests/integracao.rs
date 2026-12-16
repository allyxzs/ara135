use ara135::{catalogo_json, conceito_json, demo_json, demo_texto, grafico, json, nucleo};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn catalogo_tem_oito_conceitos_completos() {
    assert_eq!(nucleo::CONCEITOS.len(), 8);
    for c in nucleo::CONCEITOS {
        assert_eq!(c.camadas.len(), 3, "{}", c.id);
        assert_eq!(c.quiz.len(), 3, "{}", c.id);
        for camada in &c.camadas {
            assert!(camada.explicacao.len() > 40, "{}", c.id);
            assert!(!camada.analogia.is_empty());
            assert!(!camada.exemplo.is_empty());
        }
        for q in &c.quiz {
            assert!(q.correta < 3);
            assert!(!q.explicacao.is_empty());
        }
        assert!(!c.curiosidade.is_empty());
        assert!(!c.atividade.is_empty());
    }
}

#[test]
fn camadas_por_idade() {
    assert_eq!(nucleo::camada_para_idade(4).unwrap(), 0);
    assert_eq!(nucleo::camada_para_idade(6).unwrap(), 0);
    assert_eq!(nucleo::camada_para_idade(7).unwrap(), 1);
    assert_eq!(nucleo::camada_para_idade(9).unwrap(), 1);
    assert_eq!(nucleo::camada_para_idade(10).unwrap(), 2);
    assert_eq!(nucleo::camada_para_idade(12).unwrap(), 2);
    assert!(nucleo::camada_para_idade(2).is_err());
    assert!(nucleo::camada_para_idade(30).is_err());
}

#[test]
fn buscar_por_id_e_nome() {
    assert!(nucleo::buscar("gravidade").is_some());
    assert!(nucleo::buscar("Gravidade").is_some());
    assert!(nucleo::buscar("ciclo-da-agua").is_some());
    assert!(nucleo::buscar("inexistente").is_none());
}

#[test]
fn explicacao_muda_com_a_idade() {
    let c = nucleo::buscar("fracoes").unwrap();
    let pequeno = conceito_json(c, 5).unwrap();
    let maior = conceito_json(c, 11).unwrap();
    assert!(pequeno.contains("4–6 anos"));
    assert!(maior.contains("10–12 anos"));
    assert_ne!(pequeno, maior);
    assert!(conceito_json(c, 40).is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_texto(), demo_texto());
    assert_eq!(demo_json(), demo_json());
    assert!(demo_texto().contains("Gravidade"));
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("conceitos por área"));
}

#[test]
fn json_minimo() {
    assert_eq!(json::texto("a\"b\nç"), "\"a\\\"b\\nç\"");
    let corpo = "{\"conceito\":\"vulcoes\",\"idade\":9}";
    assert_eq!(json::campo_texto(corpo, "conceito").unwrap(), "vulcoes");
    assert_eq!(json::campo_numero(corpo, "idade").unwrap(), 9);
    assert!(json::campo_texto(corpo, "nada").is_none());
    assert!(catalogo_json().contains("sistema-solar"));
}

struct ServidorTeste(Child, u16);

impl Drop for ServidorTeste {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn subir_servidor() -> ServidorTeste {
    // Porta efêmera livre: abre e fecha um listener para descobrir uma.
    let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    drop(ouvinte);
    let filho = Command::new(env!("CARGO_BIN_EXE_ara135"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir servidor");
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            return ServidorTeste(filho, porta);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("servidor não subiu");
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_pagina_demo_e_post() {
    let servidor = subir_servidor();
    let porta = servidor.1;

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"agente\":\"ara135\""));
    assert!(health.contains("\"porta\":1350"));

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(pagina.contains("Ensino para Crianças"));
    assert!(pagina.contains("cartao"));

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(demo.contains("gravidade"));

    let corpo = "{\"conceito\":\"vulcoes\",\"idade\":5}";
    let post = pedir(
        porta,
        &format!(
            "POST /api/explicar HTTP/1.1\r\nhost: x\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("4–6 anos"));

    let corpo_ruim = "{\"conceito\":\"nada\",\"idade\":5}";
    let erro = pedir(
        porta,
        &format!(
            "POST /api/explicar HTTP/1.1\r\nhost: x\r\ncontent-length: {}\r\n\r\n{corpo_ruim}",
            corpo_ruim.len()
        ),
    );
    assert!(erro.contains("400"), "{erro}");

    let nada = pedir(porta, "GET /nada HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(nada.contains("404"));
}
