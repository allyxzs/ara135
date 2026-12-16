//! ARA 135 — Ensino para Crianças: núcleo local.
//!
//! Catálogo de conceitos difíceis explicados em três camadas por faixa
//! etária (4–6, 7–9, 10–12 anos), cada um com analogia, exemplo,
//! curiosidade, atividade segura e quiz. Sem rede, sem crates.

pub struct Camada {
    pub faixa: &'static str,
    pub explicacao: &'static str,
    pub analogia: &'static str,
    pub exemplo: &'static str,
}

pub struct PerguntaQuiz {
    pub pergunta: &'static str,
    pub opcoes: [&'static str; 3],
    pub correta: usize,
    pub explicacao: &'static str,
}

pub struct Conceito {
    pub id: &'static str,
    pub nome: &'static str,
    pub area: &'static str,
    pub cor: &'static str,
    pub camadas: [Camada; 3],
    pub curiosidade: &'static str,
    pub atividade: &'static str,
    pub quiz: [PerguntaQuiz; 3],
}

pub const DATA_REFERENCIA: &str = "2026-12-16";

pub const CONCEITOS: &[Conceito] = &[
    Conceito {
        id: "gravidade",
        nome: "Gravidade",
        area: "Física",
        cor: "#38bdf8",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "A Terra puxa tudo para perto dela, como um abraço gigante. É por isso que a bola cai no chão e a gente não sai flutuando.",
                analogia: "Imagine um ímã enorme escondido no meio da Terra, chamando tudo para baixo.",
                exemplo: "Solte uma colher: ela sempre cai para o chão, nunca para o teto." },
            Camada { faixa: "7–9 anos",
                explicacao: "Gravidade é a força que atrai os objetos uns para os outros. A Terra é tão grande que a gravidade dela puxa você, o mar e até a Lua.",
                analogia: "Pense numa cama elástica com uma bola pesada no meio: bolinhas menores rolam em volta dela, como a Lua em volta da Terra.",
                exemplo: "A Lua não cai na Terra porque está girando rápido ao redor dela — está sempre caindo, mas errando o chão." },
            Camada { faixa: "10–12 anos",
                explicacao: "Newton percebeu que a mesma força que derruba a maçã mantém a Lua em órbita. A gravidade aumenta com a massa e diminui com a distância: na Lua, você pesaria cerca de seis vezes menos.",
                analogia: "É como uma rede invisível: quanto mais pesado o objeto, mais fundo ele afunda a rede e mais forte puxa os vizinhos.",
                exemplo: "Astronautas na estação espacial parecem flutuar porque estão em queda livre contínua ao redor da Terra." },
        ],
        curiosidade: "Se você pulasse num buraco que atravessasse a Terra, levaria cerca de 42 minutos para chegar ao outro lado — só com a gravidade!",
        atividade: "Solte ao mesmo tempo uma folha de papel aberta e uma amassada em bolinha: qual cai primeiro? Por quê?",
        quiz: [
            PerguntaQuiz { pergunta: "Por que a bola cai no chão quando soltamos?",
                opcoes: ["O vento empurra", "A gravidade da Terra puxa", "A bola quer descansar"],
                correta: 1, explicacao: "A gravidade da Terra atrai tudo para o centro dela." },
            PerguntaQuiz { pergunta: "Na Lua, seu peso seria…",
                opcoes: ["Maior", "Igual", "Menor"],
                correta: 2, explicacao: "A Lua tem menos massa, então a gravidade dela é mais fraca." },
            PerguntaQuiz { pergunta: "Por que a Lua não cai na Terra?",
                opcoes: ["Está presa por cordas", "Gira ao redor em órbita", "Não tem gravidade lá"],
                correta: 1, explicacao: "Ela cai continuamente, mas o movimento lateral faz ela errar a Terra." },
        ],
    },
    Conceito {
        id: "fotossintese",
        nome: "Fotossíntese",
        area: "Natureza",
        cor: "#4ade80",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "A planta cozinha a própria comida usando luz do Sol, água e ar. Enquanto cozinha, ela solta o ar limpinho que a gente respira.",
                analogia: "A folha é uma panelinha verde que só funciona com o fogão do Sol aceso.",
                exemplo: "Uma plantinha no escuro fica fraca e amarela; no Sol, fica verde e forte." },
            Camada { faixa: "7–9 anos",
                explicacao: "Nas folhas, a clorofila (o verde) captura a luz do Sol e usa essa energia para transformar água e gás carbônico em açúcar, o alimento da planta. O oxigênio é o que sobra e sai para o ar.",
                analogia: "É uma fábrica que usa energia solar: entra água e ar, sai comida para a planta e oxigênio para nós.",
                exemplo: "Quase todo o oxigênio da atmosfera foi produzido por fotossíntese ao longo de bilhões de anos." },
            Camada { faixa: "10–12 anos",
                explicacao: "A fotossíntese tem duas fases: a luminosa, que captura energia e quebra moléculas de água liberando oxigênio, e o ciclo de Calvin, que monta glicose a partir do CO₂. É a porta de entrada da energia solar nos seres vivos.",
                analogia: "Como uma usina em duas salas: na primeira, a luz carrega baterias; na segunda, as baterias montam o açúcar.",
                exemplo: "Uma árvore grande pode produzir oxigênio suficiente para duas pessoas respirarem por um ano." },
        ],
        curiosidade: "As algas dos oceanos fazem cerca de metade da fotossíntese do planeta — metade do seu oxigênio vem do mar!",
        atividade: "Coloque uma folha dentro de um copo com água no Sol e observe as bolhinhas de oxigênio se formando.",
        quiz: [
            PerguntaQuiz { pergunta: "O que a planta usa para fazer fotossíntese?",
                opcoes: ["Luz, água e gás carbônico", "Só terra", "Vento e chuva"],
                correta: 0, explicacao: "Luz do Sol + água + CO₂ viram açúcar e oxigênio." },
            PerguntaQuiz { pergunta: "O que a fotossíntese libera para o ar?",
                opcoes: ["Fumaça", "Oxigênio", "Vapor de açúcar"],
                correta: 1, explicacao: "O oxigênio é o resíduo da quebra da água." },
            PerguntaQuiz { pergunta: "Qual parte da folha captura a luz?",
                opcoes: ["A raiz", "A clorofila", "A casca"],
                correta: 1, explicacao: "A clorofila é o pigmento verde que absorve a luz." },
        ],
    },
    Conceito {
        id: "fracoes",
        nome: "Frações",
        area: "Matemática",
        cor: "#fbbf24",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "Fração é um pedaço de um todo dividido em partes iguais. Metade da pizza é um de dois pedaços do mesmo tamanho.",
                analogia: "É como repartir um bolo entre amigos: cada pedaço igual é uma fração do bolo.",
                exemplo: "Se você e um amigo dividem uma laranja ao meio, cada um fica com 1/2." },
            Camada { faixa: "7–9 anos",
                explicacao: "Numa fração, o número de baixo (denominador) diz em quantas partes iguais o todo foi dividido, e o de cima (numerador) diz quantas partes pegamos. 3/4 são três de quatro partes.",
                analogia: "Pense numa barra de chocolate com 8 quadradinhos: comer 3 é comer 3/8 da barra.",
                exemplo: "1/2 é o mesmo que 2/4 e 4/8 — frações equivalentes, mesmo pedaço com cortes diferentes." },
            Camada { faixa: "10–12 anos",
                explicacao: "Frações são números: ficam entre os inteiros na reta numérica. Para somar frações de denominadores diferentes, primeiro igualamos os denominadores — como traduzir para a mesma língua antes de conversar.",
                analogia: "É como somar moedas de países diferentes: converta tudo para a mesma moeda e some.",
                exemplo: "1/2 + 1/3 = 3/6 + 2/6 = 5/6. E 7/4 é maior que 1: são dois inteiros quase completos." },
        ],
        curiosidade: "Os egípcios antigos só usavam frações com numerador 1, como 1/2, 1/3 e 1/7 — somar era uma aventura!",
        atividade: "Dobre uma folha ao meio três vezes e pinte 3 dos 8 retângulos: você pintou 3/8 da folha.",
        quiz: [
            PerguntaQuiz { pergunta: "Em 3/4, o número 4 significa…",
                opcoes: ["Partes que pegamos", "Partes iguais do todo", "O resultado"],
                correta: 1, explicacao: "O denominador conta as partes iguais da divisão." },
            PerguntaQuiz { pergunta: "Qual fração é igual a 1/2?",
                opcoes: ["2/4", "1/3", "3/4"],
                correta: 0, explicacao: "2/4 é a mesma metade, cortada em mais pedaços." },
            PerguntaQuiz { pergunta: "Quanto é 1/2 + 1/2?",
                opcoes: ["2/4", "1 inteiro", "1/4"],
                correta: 1, explicacao: "Duas metades formam o todo." },
        ],
    },
    Conceito {
        id: "ciclo-da-agua",
        nome: "Ciclo da Água",
        area: "Natureza",
        cor: "#22d3ee",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "A água viaja sem parar: o Sol esquenta o mar e a água sobe invisível, vira nuvem, cai como chuva e volta para os rios e o mar.",
                analogia: "É uma roda-gigante da água: sobe, gira na nuvem e desce como chuva.",
                exemplo: "A poça no quintal some num dia de Sol porque a água subiu para o céu." },
            Camada { faixa: "7–9 anos",
                explicacao: "O ciclo tem etapas: evaporação (a água vira vapor), condensação (o vapor vira gotinhas nas nuvens), precipitação (chuva, neve) e coleta (rios, lagos, lençóis subterrâneos). A energia vem do Sol.",
                analogia: "Como a tampa da panela: o vapor sobe, encontra o frio, vira gotinha e escorre de volta.",
                exemplo: "A água que você bebe hoje já foi bebida por dinossauros — ela só muda de lugar e de estado." },
            Camada { faixa: "10–12 anos",
                explicacao: "Cerca de 97% da água da Terra está nos oceanos. A evaporação deixa o sal para trás, por isso a chuva é doce. Plantas também devolvem água ao ar pela transpiração, ajudando a formar nuvens sobre florestas.",
                analogia: "A floresta funciona como uma bomba verde: puxa água do solo e a sopra para o céu, fazendo chover mais adiante.",
                exemplo: "Os 'rios voadores' da Amazônia carregam vapor da floresta até o sul do Brasil." },
        ],
        curiosidade: "Uma nuvem de tempestade pode pesar o mesmo que 100 elefantes — e mesmo assim flutua!",
        atividade: "Coloque água morna num pote com tampa e gelo por cima: veja as gotinhas se formarem na tampa, como uma nuvem.",
        quiz: [
            PerguntaQuiz { pergunta: "Como se chama a água virando vapor?",
                opcoes: ["Condensação", "Evaporação", "Precipitação"],
                correta: 1, explicacao: "Evaporação é a passagem do líquido para o vapor." },
            PerguntaQuiz { pergunta: "Quem dá energia para o ciclo da água?",
                opcoes: ["A Lua", "O vento", "O Sol"],
                correta: 2, explicacao: "O Sol aquece a água e faz ela evaporar." },
            PerguntaQuiz { pergunta: "Por que a chuva não é salgada?",
                opcoes: ["O sal fica no mar ao evaporar", "As nuvens filtram com açúcar", "A chuva vem dos rios"],
                correta: 0, explicacao: "Só a água evapora; o sal permanece no oceano." },
        ],
    },
    Conceito {
        id: "eletricidade",
        nome: "Eletricidade",
        area: "Física",
        cor: "#facc15",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "Eletricidade é uma energia que viaja pelos fios e acende a luz, liga a TV e faz o ventilador girar. Ela é forte e só adulto mexe em tomada.",
                analogia: "Pense em formiguinhas correndo dentro do fio, levando energia de um lugar para outro.",
                exemplo: "Ao apertar o interruptor, você abre a portinha para as formiguinhas passarem até a lâmpada." },
            Camada { faixa: "7–9 anos",
                explicacao: "A eletricidade é o movimento de partículas minúsculas chamadas elétrons dentro de materiais condutores, como os fios de cobre. Pilhas e tomadas empurram esses elétrons pelo circuito.",
                analogia: "É como água num cano: a pilha é a bomba, o fio é o cano e a lâmpada é a roda d'água que gira com o fluxo.",
                exemplo: "Um circuito só funciona fechado: se o fio desconecta, os elétrons param e a luz apaga." },
            Camada { faixa: "10–12 anos",
                explicacao: "Tensão (volts) é o empurrão, corrente (ampères) é quantos elétrons passam por segundo e resistência (ohms) é o quanto o material dificulta a passagem. A relação é V = R × I, a lei de Ohm.",
                analogia: "Numa mangueira: tensão é a pressão da torneira, corrente é a vazão e resistência é o aperto que você dá na mangueira.",
                exemplo: "Uma lâmpada LED usa cerca de 8 vezes menos energia que uma incandescente antiga para a mesma luz." },
        ],
        curiosidade: "Um raio é eletricidade natural tão quente que esquenta o ar a 30 mil graus — cinco vezes a superfície do Sol!",
        atividade: "Com um adulto, monte um circuito com pilha, fio e lâmpada de lanterna. Nunca use a tomada para experimentos.",
        quiz: [
            PerguntaQuiz { pergunta: "O que se move dentro do fio?",
                opcoes: ["Elétrons", "Água", "Ar quente"],
                correta: 0, explicacao: "A corrente elétrica é o fluxo de elétrons." },
            PerguntaQuiz { pergunta: "Para a lâmpada acender, o circuito precisa estar…",
                opcoes: ["Aberto", "Fechado", "Molhado"],
                correta: 1, explicacao: "Os elétrons precisam de um caminho completo." },
            PerguntaQuiz { pergunta: "Quem pode mexer em tomadas?",
                opcoes: ["Qualquer um", "Só adultos", "Só com luvas de pano"],
                correta: 1, explicacao: "Eletricidade da tomada é perigosa: só adultos." },
        ],
    },
    Conceito {
        id: "vulcoes",
        nome: "Vulcões",
        area: "Terra",
        cor: "#fb7185",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "Debaixo da Terra há rocha derretida e bem quente. Às vezes ela escapa por uma montanha especial, o vulcão, como uma panela de pressão soltando vapor.",
                analogia: "É como agitar uma garrafa de refrigerante e abrir: o gás empurra tudo para fora.",
                exemplo: "A lava que sai do vulcão esfria e vira pedra nova, aumentando a montanha." },
            Camada { faixa: "7–9 anos",
                explicacao: "A crosta da Terra é feita de placas gigantes que se movem devagar. Onde elas se encontram, rocha derretida (magma) pode subir e sair como lava, cinzas e gases numa erupção.",
                analogia: "Pense na Terra como um ovo cozido rachado: a casca são as placas, e pelas rachaduras escapa o interior quente.",
                exemplo: "O Havaí nasceu de vulcões no meio do oceano, camada sobre camada de lava resfriada." },
            Camada { faixa: "10–12 anos",
                explicacao: "Existem vulcões de escudo (lava fluida, erupções calmas) e estratovulcões (lava viscosa, erupções explosivas). Cinzas vulcânicas fertilizam o solo, mas nuvens de cinza podem esfriar o clima do planeta por anos.",
                analogia: "Lava fluida é como mel escorrendo; lava viscosa é como pasta de dente entupida — a pressão explode.",
                exemplo: "A erupção do Tambora, em 1815, causou o 'ano sem verão' de 1816 em vários países." },
        ],
        curiosidade: "O maior vulcão do sistema solar fica em Marte: o Monte Olimpo é quase três vezes a altura do Everest!",
        atividade: "Faça um vulcão de bicarbonato e vinagre com um adulto: a espuma mostra como o gás empurra a 'lava'.",
        quiz: [
            PerguntaQuiz { pergunta: "Como se chama a rocha derretida dentro da Terra?",
                opcoes: ["Lava", "Magma", "Cinza"],
                correta: 1, explicacao: "Dentro é magma; quando sai, vira lava." },
            PerguntaQuiz { pergunta: "A crosta da Terra é feita de…",
                opcoes: ["Uma peça só", "Placas que se movem", "Gelo"],
                correta: 1, explicacao: "As placas tectônicas se movem alguns centímetros por ano." },
            PerguntaQuiz { pergunta: "O que acontece com a lava ao esfriar?",
                opcoes: ["Some", "Vira pedra nova", "Vira água"],
                correta: 1, explicacao: "Lava resfriada solidifica e forma rocha nova." },
        ],
    },
    Conceito {
        id: "sistema-solar",
        nome: "Sistema Solar",
        area: "Espaço",
        cor: "#a78bfa",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "O Sol é uma estrela gigante no meio, e oito planetas giram ao redor dele, como crianças de mãos dadas numa roda. A Terra é um desses planetas.",
                analogia: "Imagine uma fogueira no meio do quintal e todo mundo andando em círculos ao redor para se esquentar.",
                exemplo: "A Terra leva um ano inteiro para dar uma volta completa ao redor do Sol." },
            Camada { faixa: "7–9 anos",
                explicacao: "Os planetas, em ordem, são Mercúrio, Vênus, Terra, Marte, Júpiter, Saturno, Urano e Netuno. Os quatro primeiros são rochosos; os outros, gigantes de gás e gelo. A gravidade do Sol segura todos em órbita.",
                analogia: "É uma família: o Sol é o centro, os planetas rochosos são os filhos pequenos perto dele e os gigantes moram longe.",
                exemplo: "Júpiter é tão grande que caberiam mais de mil Terras dentro dele." },
            Camada { faixa: "10–12 anos",
                explicacao: "O sistema solar se formou há 4,6 bilhões de anos de uma nuvem de gás e poeira que colapsou. A luz do Sol leva cerca de 8 minutos para chegar à Terra, e Netuno leva 165 anos para completar uma órbita.",
                analogia: "Se o Sol fosse uma bola de basquete, a Terra seria uma sementinha a 26 metros de distância.",
                exemplo: "Saturno flutuaria numa piscina gigante: a densidade média dele é menor que a da água." },
        ],
        curiosidade: "Um dia em Vênus dura mais que um ano em Vênus: ele gira tão devagar que o ano termina antes do dia!",
        atividade: "Desenhe os planetas em ordem numa tira de papel e pinte cada um com suas cores.",
        quiz: [
            PerguntaQuiz { pergunta: "Quantos planetas giram ao redor do Sol?",
                opcoes: ["6", "8", "10"],
                correta: 1, explicacao: "São oito planetas reconhecidos." },
            PerguntaQuiz { pergunta: "Qual é o maior planeta?",
                opcoes: ["Saturno", "Terra", "Júpiter"],
                correta: 2, explicacao: "Júpiter é o gigante do sistema solar." },
            PerguntaQuiz { pergunta: "Quanto tempo a luz do Sol leva até a Terra?",
                opcoes: ["8 minutos", "8 horas", "8 dias"],
                correta: 0, explicacao: "Cerca de 8 minutos viajando a 300 mil km por segundo." },
        ],
    },
    Conceito {
        id: "corpo-humano",
        nome: "Corpo Humano",
        area: "Natureza",
        cor: "#f472b6",
        camadas: [
            Camada { faixa: "4–6 anos",
                explicacao: "Seu corpo é uma máquina incrível: o coração bate como um tambor, os pulmões enchem de ar como balões e o cérebro é o chefe que comanda tudo.",
                analogia: "Pense numa cidade: o coração é a bomba de água, os pulmões são as árvores e o cérebro é a prefeitura.",
                exemplo: "Coloque a mão no peito depois de correr: o tambor do coração bate bem mais rápido." },
            Camada { faixa: "7–9 anos",
                explicacao: "O coração bombeia sangue que leva oxigênio dos pulmões para todo o corpo e traz de volta o gás carbônico. Os ossos sustentam, os músculos movem e o cérebro coordena tudo com sinais elétricos.",
                analogia: "O sangue é um trem de entregas: carrega oxigênio e comida para cada célula e recolhe o lixo.",
                exemplo: "Você tem cerca de 206 ossos — e o menor deles, no ouvido, é do tamanho de um grão de arroz." },
            Camada { faixa: "10–12 anos",
                explicacao: "O corpo tem trilhões de células organizadas em tecidos, órgãos e sistemas. O sistema nervoso transmite sinais a até 400 km/h, e o coração bate cerca de 100 mil vezes por dia sem você pensar nisso.",
                analogia: "É uma orquestra: cada sistema toca seu instrumento e o cérebro é o maestro que mantém o ritmo.",
                exemplo: "Seu intestino tem cerca de 9 metros — se esticado, seria mais alto que uma girafa." },
        ],
        curiosidade: "Seu nariz consegue reconhecer mais de um trilhão de cheiros diferentes!",
        atividade: "Conte seus batimentos por 15 segundos em repouso e depois de pular 30 vezes. Compare os números.",
        quiz: [
            PerguntaQuiz { pergunta: "Qual órgão bombeia o sangue?",
                opcoes: ["Pulmão", "Coração", "Estômago"],
                correta: 1, explicacao: "O coração é a bomba do sistema circulatório." },
            PerguntaQuiz { pergunta: "Onde o sangue pega oxigênio?",
                opcoes: ["Nos pulmões", "Nos ossos", "Na pele"],
                correta: 0, explicacao: "Nos pulmões o sangue troca CO₂ por oxigênio." },
            PerguntaQuiz { pergunta: "Quem comanda o corpo todo?",
                opcoes: ["O fígado", "O cérebro", "O joelho"],
                correta: 1, explicacao: "O cérebro coordena sentidos, movimentos e pensamentos." },
        ],
    },
];

pub fn buscar(id: &str) -> Option<&'static Conceito> {
    let alvo = id.trim().to_lowercase();
    CONCEITOS.iter().find(|c| c.id == alvo || c.nome.to_lowercase() == alvo)
}

/// Índice da camada para a idade (4–6 → 0, 7–9 → 1, 10+ → 2).
pub fn camada_para_idade(idade: u32) -> Result<usize, String> {
    match idade {
        3..=6 => Ok(0),
        7..=9 => Ok(1),
        10..=14 => Ok(2),
        _ => Err(format!("idade {idade} fora do público-alvo (3 a 14 anos)")),
    }
}

pub fn areas() -> Vec<(&'static str, usize)> {
    let mut lista: Vec<(&'static str, usize)> = Vec::new();
    for c in CONCEITOS {
        match lista.iter_mut().find(|(a, _)| *a == c.area) {
            Some((_, n)) => *n += 1,
            None => lista.push((c.area, 1)),
        }
    }
    lista
}

pub fn total_perguntas_quiz() -> usize {
    CONCEITOS.iter().map(|c| c.quiz.len()).sum()
}
