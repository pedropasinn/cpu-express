# CPU Express para Omarchy

![Combate contra o OOM KILLER](assets/luta.gif)

Um roguelite ferroviário que mora numa faixa na borda da tela. **Seu trem é um pipeline**: cada vagão é um comando do shell e a ordem decide a viagem. `cron | dd` dispara o canhão de graça, `sudo` reforça quem vem depois, `tee` repete quem veio antes.

A arte é o acervo original do CPU Express, com os mesmos vagões, locomotivas e paisagens. Ela ganhou céu e astros que seguem o relógio, farol, chuva, névoa de combate e fumaça ligada ao uso da CPU. O tema do Omarchy pinta só a moldura do painel.

![A faixa em três atos](assets/faixas.png)

## Instalar

```bash
cd omarchy
./install.sh
```

Compila e instala só para o seu usuário, sem sudo. Funciona no Omarchy 4 (Lua, omarchy-shell) e no 3 (`.conf`, Waybar). O script:

- põe o programa em `~/.local/bin/cpu-express` e um atalho no lançador;
- cria `SUPER + R` (painel) e `SUPER + SHIFT + R` (esconder a faixa), se estiverem livres;
- abre a faixa junto com a sessão e acompanha a troca de tema;
- no Omarchy 4, adiciona um ícone à barra, que mostra `!` quando o jogo espera uma decisão.

Cada arquivo editado ganha uma cópia `.antes-do-cpu-express`. Há opções para pular partes (`./install.sh --help`), e `./install.sh --remover` desfaz tudo e mantém o progresso.

## Jogar

São três atos (`/home`, `/var`, `/dev`), com oito paradas cada e um chefe no fim. Uma viagem completa tem uns quatro minutos de combate, mais as decisões.

| Tecla | Ação |
| --- | --- |
| `1` a `7` | overclock: com a barra amarela, dispara em dobro e custa 1 de vapor; antes disso custa 3 |
| `Espaço` | apito: arremessa tudo que agarrou o trem |
| `hjkl`, setas, `Enter` | navegar e escolher |
| `Tab` | ver e reordenar o trem (`H`/`L`), vender (`x`), abandonar (`R`) |
| `b` | manual de vagões, inimigos e dotfiles |
| `a` | piloto automático, que rende metade da experiência |
| `p`, `m`, `?`, `Esc` | pausa, som, ajuda, fechar |

Com o painel fechado, a viagem continua na faixa. Clique num vagão para overclock, na locomotiva para apitar e no resto para abrir o painel. O botão direito pausa.

![Escolha de vagão](assets/vagoes.png)

O jogo conversa com a máquina:

- **Encomendas.** `cpu-express carga cargo build` roda o comando normalmente e engata um vagão que o acompanha. Quando ele termina, um aviso aparece na faixa. Entregas bem-sucedidas de mais de 5 s rendem ciclos (três por ato). Entrada, saída e código de retorno são os do comando.
- **Elites** levam o nome do processo mais pesado do momento.
- **CPU.** O vagão `top` bate mais forte quanto mais ocupado estiver o processador.

Vencer em `nice 0` libera `nice 1`, e assim até 10. A experiência libera locomotivas e vagões.

## Convivência com o sistema

- A faixa reserva seu espaço, como uma barra; as janelas se ajeitam acima dela.
- O jogo espera quando a faixa está escondida, sob uma janela em tela cheia ou com a tela apagada. Nada avança offline.
- Cada pixel do jogo ocupa um número inteiro de pixels da tela, também em escalas como 1,5.
- Nada usa a rede. O nome dos comandos e processos aparece só na tela e não é gravado, com uma exceção: o nome do elite atual fica no save.

Preferências (monitor, topo ou base, tamanho do pixel, quadros, som) ficam em `~/.config/cpu-express/config.toml`, criado e comentado na primeira execução. O progresso fica em `~/.local/state/cpu-express/save.json`. Um save ilegível é guardado ao lado, e um de versão mais nova nunca é sobrescrito.

`cpu-express --help` lista os comandos.

### Waybar

No Omarchy 3, adicione `"custom/cpu-express"` a `modules-right` em `~/.config/waybar/config.jsonc` e o bloco:

```json
"custom/cpu-express": {
  "exec": "~/.local/bin/cpu-express status",
  "return-type": "json",
  "interval": 3,
  "on-click": "~/.local/bin/cpu-express toggle",
  "on-click-right": "~/.local/bin/cpu-express pause"
}
```

## Desenvolver

Crate independente da versão Windows na raiz. As regras (`battle`, `run`, `content`) não conhecem tela; `game` recebe tempo e teclas; `wayland` cuida das superfícies.

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release --example balance -- 300 0                        # 300 viagens por estratégia, nice 0
cargo run --release --example panels -- pasta-de-saida colors.toml    # todas as telas em PNG
```

### O que foi verificado

Em um contêiner Linux, com sway 1.9 sem monitor físico: faixa e painel, teclado, mouse, som por `pacat`, troca de tema, escala 1,5, troca de monitor, encomendas e módulo na Waybar. O consumo medido ali, com desenho por software em 1080p, foi de 3 a 6% de um núcleo só com a faixa e 16% com o painel aberto. O instalador foi testado em cópias das configurações do Omarchy 4.0.0 alpha e em arquivos mínimos no formato do 3.

No simulador, em `nice 0`, quem joga ativamente e monta bem o trem vence de 54 a 72% das viagens conforme a locomotiva; quem só assiste, de 17 a 38%; decisões aleatórias, até 1%.

**Ainda não rodou num Omarchy real.** Falta confirmar no Hyprland a pausa em tela cheia, os atalhos e o ícone na barra do omarchy-shell.
