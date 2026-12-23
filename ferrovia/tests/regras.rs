use cpu_express::canvas::Canvas;
use cpu_express::game::{Ask, Key};
use ferrovia::disco::{Config, Disco};
use ferrovia::epoca::{self, Epoca};
use ferrovia::historias::{PESSOAS, Pedido, Quem};
use ferrovia::ipc::Request;
use ferrovia::jogo::Jogo;
use ferrovia::linha::{self, PARANA};

const N: usize = 14;
use ferrovia::mundo::{Dia, Evento, Mundo, Projeto};
use ferrovia::trem::{Carro, FICHAS, Tipo, nota};

const DT: f32 = 1.0 / 30.0;

fn trem(t: &[Tipo]) -> Vec<Carro> {
    t.iter().map(|t| Carro::novo(*t)).collect()
}

fn rodar(m: &mut Mundo, segundos: f32, cpu: f32) -> Vec<Evento> {
    for _ in 0..(segundos / DT) as usize {
        m.passo(DT, cpu, false);
    }
    std::mem::take(&mut m.eventos)
}

#[test]
fn fichas_na_ordem_dos_tipos_e_estacoes_em_ordem() {
    for (i, f) in FICHAS.iter().enumerate() {
        assert_eq!(f.tipo as usize, i);
    }
    for (i, p) in PESSOAS.iter().enumerate() {
        assert_eq!(p.quem as usize, i);
    }
    assert!(linha::achar(PARANA).unwrap().estacoes.windows(2).all(|w| w[0].km < w[1].km));
}

#[test]
fn a_posicao_muda_a_nota() {
    use Tipo::*;
    let n = |t: &[Tipo], i| nota(&trem(t), i, false).0;
    assert_eq!(n(&[Passageiros, Restaurante, Passageiros], 0), 2);
    assert_eq!(n(&[Cargueiro, Passageiros], 1), -1);
    assert_eq!(n(&[Cargueiro, Correio], 1), 3);
    assert_eq!(n(&[Correio, Cargueiro], 0), 0);
    assert_eq!(n(&[Tanque, Cargueiro], 0), 3);
    assert_eq!(n(&[Cargueiro, Tanque], 1), -3);
    assert_eq!(n(&[Gondola, Gondola, Gondola], 1), 4);
    assert_eq!(n(&[Dormitorio, Restaurante, Passageiros, Correio], 0), 5);
    assert_eq!(nota(&trem(&[Panoramico]), 0, true).0, 3);
}

#[test]
fn sozinho_o_trem_vai_e_volta_e_rende() {
    let mut m = Mundo::novo(9);
    m.seguir = false;
    let antes = m.moedas;
    // A linha inteira, ida e volta, com as paradas: perto de uma hora e meia.
    let ev = rodar(&mut m, 5700.0, 0.15);
    let chegadas = ev.iter().filter(|e| **e == Evento::Chegou).count();
    assert!(chegadas >= 2 * (N - 1), "{chegadas}");
    assert!(m.moedas > antes + 200 && m.moedas < antes + 2500, "{}", m.moedas);
    assert!(m.valido());
    assert!(m.capitulos.iter().all(|c| *c == 0), "pessoas esperam pelo jogador");
}

#[test]
fn cpu_no_maximo_o_dia_todo_nao_e_estrategia() {
    let km = |cpu| {
        let mut m = Mundo::novo(4);
        rodar(&mut m, 4.0 * 3600.0, cpu);
        m.km
    };
    let (calmo, cheio) = (km(0.1), km(1.0));
    assert!(cheio / calmo < 1.05, "{calmo} {cheio}");
    let mut m = Mundo::novo(4);
    m.media = 0.1;
    assert!(m.cruzeiro(0.9) > m.cruzeiro(0.1) * 1.3, "um pico precisa ser sentido");
}

#[test]
fn com_o_painel_aberto_o_trem_espera_a_decisao() {
    let mut m = Mundo::novo(2);
    for _ in 0..20_000 {
        m.passo(DT, 0.1, true);
    }
    assert!(m.parado.is_some());
    while m.ha_embarque() {
        let k = (0..m.ofertas.len()).find(|k| m.lugar(&m.ofertas[*k]).is_some()).unwrap();
        assert!(m.embarcar(k));
    }
    for _ in 0..3000 {
        m.passo(DT, 0.1, true);
    }
    assert!(m.parado.is_none() || m.km > 0.0);
}

/// Toda história precisa ser possível, com um trem que o jogo permite montar.
#[test]
fn todas_as_historias_chegam_ao_fim() {
    let mut m = Mundo::novo(6);
    m.vagas = 6;
    m.seguir = false;
    for _ in 0..400 {
        if m.capitulos.iter().all(|c| *c == 4) {
            break;
        }
        if m.parado.is_some() {
            for k in (0..m.ofertas.len()).rev() {
                let Some(q) = m.ofertas[k].quem else { continue };
                use Tipo::*;
                let livre = m.trem.iter().all(|c| c.lote.is_none());
                if livre {
                    let cap = &q.pessoa().capitulos[usize::from(m.capitulos[q as usize])];
                    m.trem = trem(match cap.pedido {
                        Pedido::Dormitorio => &[Dormitorio, Correio],
                        Pedido::Restaurante => &[Restaurante, Passageiros],
                        _ => &[Panoramico],
                    });
                    assert!(m.embarcar(k), "{} não embarcou", q.pessoa().nome);
                }
            }
            m.partir();
        }
        while m.parado.is_none() {
            m.passo(DT, 0.1, false);
        }
    }
    assert_eq!(m.capitulos, vec![4; 5]);
    assert_eq!(m.maquinas.len(), 6);
    assert_eq!(m.esperando().count(), 0);
}

#[test]
fn comandos_rapidos_ou_falhos_nao_rendem_e_ha_teto() {
    let mut m = Mundo::novo(1);
    assert_eq!(m.comando(1.0, true), 0);
    assert_eq!(m.comando(900.0, false), 0);
    assert_eq!(m.comando(30.0, true), 6);
    let total: u32 = (0..100).map(|_| m.comando(9999.0, true)).sum();
    assert_eq!(total, 11 * 20);
}

#[test]
fn historico_antigo_nao_paga_so_commit_novo() {
    let mut m = Mundo::novo(1);
    m.eventos.clear();
    let p = |commits, lido| Projeto { caminho: "/a".into(), nome: "a".into(), commits, lido, ..Projeto::default() };
    m.projetos.push(p(0, false));
    let antes = m.moedas;
    m.projeto(p(500, true));
    assert_eq!(m.moedas, antes);
    m.projeto(p(502, true));
    assert_eq!(m.moedas, antes + 6);
    assert_eq!(m.eventos.len(), 1);
    // Reescrever o histórico para menos não quebra nem cobra.
    m.projeto(p(10, true));
    assert_eq!(m.moedas, antes + 6);
}

#[test]
fn oficina_nao_perde_vagao_nem_carga() {
    let mut m = Mundo::novo(1);
    m.moedas = 1000;
    assert!(m.comprar(Tipo::Tanque));
    assert_eq!(m.trem.len(), 4);
    assert!(m.comprar(Tipo::Gondola));
    assert_eq!(m.patio, vec![Tipo::Gondola], "sem vaga, vai para o pátio");
    assert!(!m.engatar(Tipo::Gondola));
    assert!(m.ampliar() && m.engatar(Tipo::Gondola));
    while m.ampliar() {}
    assert_eq!(m.vagas, 7);
    let k = (0..m.ofertas.len()).find(|k| m.lugar(&m.ofertas[*k]).is_some()).unwrap();
    m.embarcar(k);
    let i = m.trem.iter().position(|c| c.lote.is_some()).unwrap();
    assert!(!m.guardar(i), "vagão carregado não sai do trem");
    m.trem = trem(&[Tipo::Correio]);
    assert!(!m.guardar(0), "o trem nunca fica vazio");
}

#[test]
fn save_volta_igual_e_arquivo_ruim_e_guardado() {
    let dir = std::env::temp_dir().join(format!("ferrovia-teste-{}", std::process::id()));
    let mut m = Mundo::novo(8);
    rodar(&mut m, 200.0, 0.2);
    let mut d = Disco::novo(&dir);
    assert!(d.ler().is_none());
    d.gravar(&m).unwrap();
    let v = d.ler().unwrap();
    assert_eq!(serde_json::to_string(&v).unwrap(), serde_json::to_string(&m).unwrap());
    std::fs::write(dir.join("save.json"), r#"{"versao":1,"mundo":{"pos":99}}"#).unwrap();
    assert!(d.ler().is_none());
    assert!(std::fs::read_dir(&dir).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("danificado")));
    std::fs::write(dir.join("save.json"), r#"{"versao":9}"#).unwrap();
    assert!(d.ler().is_none());
    d.gravar(&m).unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("save.json")).unwrap(), r#"{"versao":9}"#);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_data_vira_a_pagina_do_album() {
    let mut m = Mundo::novo(1);
    m.hoje("2026-12-22");
    m.dia.km = 12.0;
    m.hoje("2026-12-22");
    assert!(m.album.is_empty());
    m.hoje("2026-12-23");
    assert_eq!((m.album.len(), m.dia.km), (1, 0.0));
}

#[test]
fn protocolo_e_configuracao() {
    for r in [
        Request::Project { add: true, path: "/home/a b/c".into() },
        Request::Project { add: false, path: "/x".into() },
        Request::ParcelEnd { id: 4, code: -1 },
        Request::Status,
    ] {
        assert_eq!(Request::decode(&r.encode()), Some(r));
    }
    let c = Config::parse("posicao = \"topo\"\nfps = 999\n");
    assert!(c.topo && c.fps == 60 && c.som);
}

/// Teclas ao acaso em todas as telas: nada pode derrubar o jogo.
#[test]
fn teclas_ao_acaso_nunca_quebram() {
    let mut j = Jogo::novo(None, 11);
    j.mundo.dia = Dia::novo("2026-12-22");
    j.mundo.moedas = 2000;
    j.abrir(true);
    let mut r = cpu_express::rng::Rng::new(1);
    let mut c = Canvas::new(480, 270);
    let mut f = Canvas::new(700, 52);
    let teclas: Vec<Key> =
        "123456hjklHLtrv ".chars().map(Key::Char).chain([Key::Enter, Key::Enter, Key::Tab, Key::Up]).collect();
    for k in 0..2500 {
        assert_eq!(j.tecla(r.pick(&teclas).unwrap()), Ask::Nothing);
        j.avancar(0.25);
        if k % 5 == 0 {
            j.desenhar_painel(&mut c);
            j.desenhar_faixa(&mut f);
        }
        if k % 3 == 0 {
            j.clique(r.below(480) as i32, r.below(255) as i32);
        }
        if k % 400 == 0 {
            j.cartas.push((Quem::Lia, 3));
        }
    }
    assert!(j.mundo.valido());
}

/// Desenha todos os trechos, horas e locomotivas, em faixas de vários tamanhos.
#[test]
fn a_cena_inteira_se_desenha() {
    use cpu_express::canvas::Canvas;
    use ferrovia::historias::MAQUINAS;
    use ferrovia::trem::FICHAS;
    for k in 0..52 {
        let mut j = ferrovia::jogo::Jogo::novo(None, 3);
        j.mundo.pos = k % 13;
        j.mundo.vilas = vec![[0, 5, 14, 40][k % 4]; 14];
        j.mundo.maquina = MAQUINAS[k % 6];
        j.mundo.trem = (0..1 + k % 7).map(|i| Carro::novo(FICHAS[(k + i) % 8].tipo)).collect();
        j.cena.hora = (k * 5 % 24) as f32;
        j.cena.cpu = 0.9;
        j.cena.assentar(&j.mundo);
        let mut f = Canvas::new(320 + k as i32 * 31, 34 + (k as i32 * 7) % 31);
        for _ in 0..40 {
            j.cena.passo(1.7, &j.mundo);
            j.desenhar_faixa(&mut f);
        }
    }
}

/// Em velocidade constante, o chão anda o mesmo tanto a cada quadro, com folga de um pixel da tela,
/// mesmo quando os quadros chegam em 16 ou 17 ms.
#[test]
fn o_cenario_nao_treme() {
    let mut j = ferrovia::jogo::Jogo::novo(None, 3);
    j.mundo.pos = 1;
    j.partir_ja();
    for _ in 0..400 {
        j.avancar(0.05);
    }
    let linha = |j: &ferrovia::jogo::Jogo| {
        let f = j.faixa_fina(1280, 38, 2);
        f.px[(37 * f.w) as usize..].to_vec()
    };
    let mut antes = linha(&j);
    let mut passos = Vec::new();
    for k in 0..240 {
        j.avancar(if k % 3 == 0 { 0.016 } else { 0.017 });
        let agora = linha(&j);
        let n = (0..12).find(|n| antes[*n..] == agora[..agora.len() - n]).expect("o chão mudou de desenho");
        passos.push(n);
        antes = agora;
    }
    let (a, b) = (*passos.iter().min().unwrap(), *passos.iter().max().unwrap());
    assert!(a > 0 && b - a <= 1, "passos entre {a} e {b}");
}

/// Chega à estação `de` no sentido certo, com a pessoa esperando.
fn com_reserva(q: Quem, composicao: &[Tipo], patio: &[Tipo]) -> (Mundo, Vec<Evento>) {
    let mut m = Mundo::novo(5);
    m.trem = trem(composicao);
    m.patio = patio.to_vec();
    m.vagas = 6;
    let cap = &q.pessoa().capitulos[0];
    let desce = cap.para > cap.de;
    // Um trecho antes, para as ofertas nascerem na chegada
    m.pos = if desce { cap.de.saturating_sub(1) } else { (cap.de + 1).min(N - 1) };
    m.desce = desce;
    if m.pos == cap.de {
        // Ponta da linha: vem do vizinho e vira ali.
        m.pos = if desce { 1 } else { N - 2 };
        m.desce = !desce;
    }
    m.parado = None;
    m.feito = 0.0;
    m.ofertas.clear();
    assert!(m.reservar(q));
    let mut ev = Vec::new();
    for _ in 0..40_000 {
        m.passo(DT, 0.1, false);
        ev.append(&mut m.eventos);
        if ev.contains(&Evento::Partiu) {
            break;
        }
    }
    (m, ev)
}

#[test]
fn quem_reservou_embarca_sozinho_e_nada_se_perde() {
    use Tipo::*;
    let todos = [Tanque, Cargueiro, Restaurante, Passageiros, Dormitorio];
    for p in &PESSOAS {
        let (m, ev) = com_reserva(p.quem, &todos, &[Panoramico, Correio]);
        assert!(ev.iter().any(|e| matches!(e, Evento::Embarcou { quem, .. } if *quem == p.quem)), "{}: {ev:?}", p.nome);
        assert!(m.trem.iter().any(|c| c.lote.as_ref().is_some_and(|l| l.quem == Some(p.quem))));
        let mut tenho: Vec<usize> = m.trem.iter().map(|c| c.tipo).chain(m.patio.clone()).map(|t| t as usize).collect();
        let mut tinha: Vec<usize> = todos.into_iter().chain([Panoramico, Correio]).map(|t| t as usize).collect();
        tenho.sort_unstable();
        tinha.sort_unstable();
        assert_eq!(tenho, tinha);
        assert!(m.valido());
    }
}

#[test]
fn sem_o_vagao_a_reserva_continua_de_pe() {
    let (m, ev) = com_reserva(Quem::Teo, &[Tipo::Tanque], &[]);
    assert!(ev.contains(&Evento::Ficou(Quem::Teo)));
    assert!(m.reservado(Quem::Teo) && m.falta(Quem::Teo).is_some());
}

#[test]
fn save_de_antes_das_paradas_novas_carrega() {
    let mut v = serde_json::to_value(Mundo::novo(3)).unwrap();
    let o = v.as_object_mut().unwrap();
    for campo in [
        "linha",
        "guardadas",
        "som_faixa",
        "reservas",
        "lembrancas",
        "conversas",
        "seguir",
        "roteiro",
        "ligacao",
        "origem",
        "voltas",
        "carimbos",
        "etapas",
        "lidas",
        "epoca",
        "ano_fixo",
        "outro_ano",
        "no_ano",
        "anos",
    ] {
        assert!(o.remove(campo).is_some());
    }
    for campo in ["vistos", "postal", "formacao", "maquina", "paradas", "notas"] {
        assert!(o["dia"].as_object_mut().unwrap().remove(campo).is_some());
    }
    let mut m: Mundo = serde_json::from_value(v).unwrap();
    m.vilas = vec![1; N];
    m.vilas[3] = 0;
    assert!(m.carimbos.is_empty(), "nenhum carimbo inventado");
    m.recuperar();
    assert_eq!((m.carimbos.len(), m.voltas), (N - 1, 1), "as entregas antigas contam como paradas");
    assert!(m.valido() && m.reservas.is_empty() && !m.som_faixa);
    assert_eq!((m.ano(), m.anos_em(0), m.anos_em(3)), (Epoca::Hoje, 8, 0), "o que já tinha carimbo é de hoje");
}

#[test]
fn a_plataforma_responde() {
    let mut j = Jogo::novo(None, 3);
    j.mundo.dia = Dia::novo("2026-12-22");
    j.abrir(true);
    let mut c = Canvas::new(480, 270);
    let n = j.mundo.ofertas.len();
    j.cursor.1 = n;
    j.tecla(Key::Enter);
    assert!(j.conversa);
    j.desenhar_painel(&mut c);
    j.cursor.1 = n + 1;
    j.tecla(Key::Enter);
    j.tecla(Key::Enter);
    assert_eq!(j.mundo.lembrancas, [0], "uma lembrança por parada");
    j.cursor.1 = n + 2;
    j.tecla(Key::Enter);
    assert!(j.mundo.parado.is_none(), "o sino parte");
    // Cada uma das paradas se desenha, no painel e na faixa
    let mut f = Canvas::new(1280, 38);
    for i in 0..N {
        j.mundo.pos = i;
        j.mundo.desce = i == 0 || i < N - 1;
        j.mundo.parado = Some(30.0);
        j.mundo.feito = 0.0;
        for _ in 0..4 {
            j.avancar(0.1);
            j.desenhar_painel(&mut c);
            j.desenhar_faixa(&mut f);
        }
    }
}

/// A água junto da via já sumiu e voltou a cada mudança de humor da paisagem.
#[test]
fn a_agua_nao_pisca() {
    let mut m = Mundo::novo(5);
    m.hoje("2026-12-22");
    m.pos = 7;
    m.parado = None;
    let mut c = ferrovia::cena::Cena::default();
    c.assentar(&m);
    let (mut antes, mut viradas, mut subia) = (c.cheia(), 0, true);
    for _ in 0..(1500.0 / DT) as usize {
        m.passo(DT, 0.1, false);
        c.passo(DT, &m);
        let agora = c.cheia();
        assert!((agora - antes).abs() < 0.02, "a água pulou de {antes} para {agora}");
        if (agora - antes).abs() > 1e-6 && (agora > antes) != subia {
            subia = agora > antes;
            viradas += 1;
        }
        antes = agora;
    }
    // Do trecho 7 ao 12: enche no 8, esvazia no 9, enche no 11 e daí em diante fica
    assert!((2..=5).contains(&viradas), "{viradas}");
}

/// Todas as linhas se leem, fazem sentido e podem ser percorridas de ponta a ponta.
#[test]
fn todas_as_linhas_rodam() {
    let todas = linha::linhas();
    let mut ids: Vec<_> = todas.iter().map(|l| l.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), todas.len());
    std::thread::scope(|s| {
        for l in todas {
            s.spawn(move || {
                assert!((6..=14).contains(&l.n()), "{}", l.id);
                assert!(l.estacoes.windows(2).all(|w| w[0].km < w[1].km), "{}", l.id);
                let mut m = Mundo::novo(4);
                m.hoje("2026-12-22");
                m.seguir = false;
                assert!(m.mudar_de_linha(l.id) || l.id == PARANA);
                let ev = rodar(&mut m, 5200.0, 0.15);
                let n = ev.iter().filter(|e| **e == Evento::Chegou).count();
                assert!(n >= l.n(), "{}: {n} chegadas", l.id);
                assert!(m.valido() && m.moedas > 100, "{}: {} moedas", l.id, m.moedas);
            });
        }
    });
}

#[test]
fn trocar_de_linha_guarda_a_outra() {
    let mut m = Mundo::novo(3);
    m.lembrar();
    m.vilas[0] = 9;
    m.pos = 4;
    m.feito = 1.0;
    let pessoas = m.capitulos.clone();
    let outra = linha::linhas()[1].id;
    assert!(m.mudar_de_linha(outra) && !m.mudar_de_linha(outra) && !m.mudar_de_linha("nenhuma"));
    assert!(m.valido() && m.pos == 0 && m.lembrancas.is_empty() && m.estante(PARANA) == 1);
    assert_eq!(m.esperando().count(), 0, "as cinco pessoas ficam no Paraná");
    // Passa pelo disco e volta
    let texto = serde_json::to_string(&m).unwrap();
    let mut m: Mundo = serde_json::from_str(&texto).unwrap();
    assert!(m.valido() && m.linha == outra);
    assert!(m.mudar_de_linha(PARANA));
    assert_eq!((m.pos, m.vilas[0], m.lembrancas.len()), (4, 9, 1));
    assert_eq!(m.capitulos, pessoas);
    assert!(m.valido());
}

#[test]
fn o_atlas_leva_a_outra_linha() {
    let mut j = Jogo::novo(None, 3);
    j.abrir(true);
    let mut c = Canvas::new(480, 270);
    for k in [Key::Char('3'), Key::Enter] {
        j.tecla(k);
        j.desenhar_painel(&mut c);
    }
    assert!(j.atlas.is_some());
    j.tecla(Key::Esc);
    assert!(j.atlas.is_none(), "Esc volta ao perfil sem fechar o painel");
    for k in [Key::Enter, Key::Down, Key::Enter] {
        j.tecla(k);
        j.desenhar_painel(&mut c);
    }
    assert_eq!(j.mundo.linha, linha::linhas()[1].id);
    assert!(j.mundo.valido() && j.atlas.is_none());
}

#[test]
fn neva_so_no_inverno_do_norte() {
    let quando = |id: &str, mes: u8| {
        let l = linha::achar(id).unwrap();
        (0..l.n() - 1).any(|t| l.neva(t, mes))
    };
    assert!(quando("bergen", 1) && quando("empire-builder", 1));
    assert!(!quando("bergen", 7) && !quando("sunset", 7));
    for l in linha::linhas().iter().filter(|l| l.regiao == linha::Regiao::Brasil) {
        assert!((1..=12).all(|m| !quando(l.id, m)), "{}", l.id);
    }
}

/// Sozinho, o trem percorre uma linha depois da outra, sem repetir e sem deixar carga pelo caminho.
#[test]
fn a_grande_viagem_segue_de_linha_em_linha() {
    let mut m = Mundo::novo(9);
    m.hoje("2026-12-22");
    let mut vistas = vec![m.linha.clone()];
    let mut regioes = std::collections::BTreeSet::from([m.l().regiao as usize]);
    for _ in 0..(8.0 * 3600.0 / DT) as usize {
        m.passo(DT, 0.15, false);
        for e in std::mem::take(&mut m.eventos) {
            if e == Evento::Seguiu {
                assert!(m.trem.iter().all(|c| c.lote.is_none()), "ninguém é levado para longe do destino");
            }
            if e == Evento::Baldeou {
                assert!(m.valido() && m.feito < 0.0 && m.proxima() == m.pos);
                assert!(m.pos == 0 || m.pos == m.n() - 1);
                vistas.push(m.linha.clone());
                regioes.insert(m.l().regiao as usize);
                // O jogo pode fechar dentro do túnel
                m = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
            }
        }
    }
    let n = vistas.len();
    assert!(n >= 8, "{vistas:?}");
    vistas.sort_unstable();
    vistas.dedup();
    assert_eq!(vistas.len(), n, "nenhuma linha se repete antes das outras");
    assert_eq!(regioes.len(), 3, "o condutor muda de ares");
    assert!(m.valido() && m.voltas_em(PARANA) == 1 && m.carimbos_em(PARANA) == N);
    assert!(m.dia.paradas.len() > 80 && m.dia.notas.len() > 10);
}

/// Quem tem reserva prende o trem à linha; tirada a reserva, ele segue pelo roteiro pedido.
#[test]
fn a_viagem_respeita_reservas_e_roteiro() {
    let mut m = Mundo::novo(9);
    m.pos = N - 1;
    m.desce = false;
    m.parado = Some(30.0);
    assert!(m.pedir_linha("glacier-express") && m.pedir_linha("bergen") && !m.pedir_linha(PARANA));
    assert!(m.pedir_linha("glacier-express"), "pedir de novo tira do roteiro");
    assert_eq!(m.roteiro, ["bergen"]);
    assert_eq!(m.segue().unwrap().id, "bergen");
    assert!(m.reservar(Quem::Lia));
    assert!(m.segue().is_none() && !m.ofertas.is_empty(), "com reserva, volta pela mesma linha");
    assert!(m.reservar(Quem::Lia));
    assert_eq!(m.segue().unwrap().id, "bergen");
    m.alternar_viagem();
    assert!(m.segue().is_none());
    m.alternar_viagem();
    m.partir();
    assert_eq!(m.eventos.last(), Some(&Evento::Seguiu));
    while m.linha == PARANA {
        m.passo(DT, 0.1, false);
    }
    assert!(m.linha == "bergen" && m.roteiro.is_empty() && m.valido());
}

/// Entre duas linhas, a faixa inteira está dentro do túnel no instante da troca.
#[test]
fn a_troca_de_linha_acontece_no_escuro() {
    for (largura, trem_de) in [(1280, 6), (1920, 7), (683, 3)] {
        let mut j = Jogo::novo(None, 4);
        j.mundo.hoje("2026-12-22");
        j.mundo.largura = largura as f32;
        j.mundo.trem = (0..trem_de).map(|i| Carro::novo(FICHAS[i % 8].tipo)).collect();
        j.mundo.vagas = 7;
        j.mundo.pos = N - 1;
        j.mundo.desce = false;
        j.mundo.parado = Some(0.1);
        j.cena.hora = 12.0;
        j.cena.assentar(&j.mundo);
        let mut antes = String::new();
        for _ in 0..6000 {
            antes.clone_from(&j.mundo.linha);
            j.avancar(1.0 / 60.0);
            if j.mundo.linha != antes {
                break;
            }
        }
        assert_ne!(j.mundo.linha, antes);
        let f = j.faixa_fina(largura, 38, 1);
        // Ao meio-dia, no alto da faixa, só a parede do túnel é escura. Entre um lampião e outro há 60 colunas.
        for x in [0, largura / 2, largura - 70] {
            let soma = |x: i32| f.px[x as usize].to_be_bytes()[1..].iter().map(|b| u32::from(*b)).sum::<u32>();
            let escura = (x..x + 70).map(soma).min().unwrap();
            assert!(escura < 150, "largura {largura}, coluna {x}: {escura}");
        }
    }
}

/// Diário, postal, números e passaporte, com qualquer sequência de teclas.
#[test]
fn o_diario_se_desenha_em_todas_as_faces() {
    let mut j = Jogo::novo(None, 3);
    j.mundo.dia = Dia::novo("2026-12-22");
    for _ in 0..4000 {
        j.avancar(0.25);
    }
    j.abrir(true);
    let mut c = Canvas::new(480, 270);
    j.tecla(Key::Char('5'));
    for k in 0..60 {
        j.desenhar_painel(&mut c);
        j.tecla([Key::Enter, Key::Down, Key::Right, Key::Left, Key::Up, Key::Down, Key::Down][k % 7]);
    }
    assert_eq!(j.novidades(), 0, "abrir o diário lê as notas");
    assert!(j.mundo.valido());
}

/// A Serra do Mar em quatro anos: o túnel muda o ano no escuro, sem que a troca apareça na tela.
#[test]
fn o_ano_muda_no_escuro() {
    for largura in [683, 1280, 1920] {
        let mut j = Jogo::novo(None, 4);
        j.mundo.hoje("2026-12-22");
        j.mundo.largura = largura as f32;
        j.mundo.seguir = false;
        j.mundo.fixar_ano(Some(Epoca::Abertura));
        j.mundo.parado = Some(0.1);
        j.cena.hora = 12.0;
        j.cena.assentar(&j.mundo);
        let mut n = 0;
        while j.mundo.ano() == Epoca::Hoje {
            j.avancar(1.0 / 60.0);
            n += 1;
            assert!(n < 200_000, "largura {largura}: o ano nunca mudou");
        }
        let f = j.faixa_fina(largura, 38, 1);
        for x in [0, largura / 2, largura - 70] {
            let soma = |x: i32| f.px[x as usize].to_be_bytes()[1..].iter().map(|b| u32::from(*b)).sum::<u32>();
            let escura = (x..x + 70).map(soma).min().unwrap();
            assert!(escura < 150, "largura {largura}, coluna {x}: {escura}");
        }
        // A próxima parada só chega depois de o trem sair do túnel.
        while j.mundo.parado.is_none() {
            j.avancar(1.0 / 60.0);
        }
        assert!(!j.cena.no_tunel(), "largura {largura}: parou dentro do túnel");
        assert_eq!(j.mundo.anos_em(j.mundo.pos), 1);
    }
}

/// Sozinho, o condutor mostra os quatro anos; escolhido um, fica nele; com reserva, volta a hoje.
#[test]
fn o_condutor_passeia_pelos_anos() {
    let mut m = Mundo::novo(5);
    m.seguir = false;
    let mut vistos = std::collections::BTreeSet::new();
    for _ in 0..60 * 60 * 60 * 3 {
        m.passo(DT, 0.1, false);
        vistos.insert(m.ano());
    }
    assert_eq!(vistos.len(), 4, "em três horas passou por {vistos:?}");
    assert!(m.valido());

    m.fixar_ano(Some(Epoca::Trinta));
    rodar(&mut m, 1500.0, 0.1);
    assert_eq!(m.ano(), Epoca::Trinta);
    rodar(&mut m, 5000.0, 0.1);
    assert_eq!(m.ano(), Epoca::Trinta, "ano fixado não muda sozinho");

    let q = PESSOAS.iter().map(|p| p.quem).find(|q| m.capitulo(*q).is_some()).expect("alguém ainda viaja");
    assert!(m.reservar(q) && m.ano_fixo.is_none());
    rodar(&mut m, 1500.0, 0.1);
    assert_eq!(m.ano(), Epoca::Hoje, "a reserva traz o trem ao presente");
}

/// Toda parada da linha tem quem fale em cada ano, e fora dela nada muda.
#[test]
fn cada_ano_tem_o_seu_morador() {
    for e in &linha::achar(PARANA).unwrap().estacoes {
        for ano in Epoca::TODAS {
            assert_eq!(epoca::morador(e, ano).is_some(), ano != Epoca::Hoje, "{}", e.nome);
        }
    }
    let mut m = Mundo::novo(2);
    m.fixar_ano(Some(Epoca::Abertura));
    assert!(m.mudar_de_linha("bergen") && m.ano() == Epoca::Hoje);
    assert!(m.mudar_de_linha(PARANA) && m.ano() == Epoca::Abertura);
}
