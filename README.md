<div align="center">

# CPU Express

**Um trem que viaja na borda da sua tela e acompanha o seu dia no computador.**

![A faixa do amanhecer à noite](ferrovia/assets/faixa.gif)

[**Jogar no navegador**](https://pedropasinn.github.io/cpu-express/) · [Baixar](https://github.com/pedropasinn/cpu-express/releases/latest) · [Instalar](#instalar)

</div>

O trem percorre ferrovias reais do Brasil, da Europa e dos Estados Unidos numa faixa de 76 pixels, enquanto você trabalha: a descida da Serra do Mar, o Pantanal, os Alpes, o deserto do Arizona. O sol da paisagem é o da sua janela. Se quiser jogar, clique nele; se não quiser, o condutor cuida da carga e a viagem segue.

Não há combate, energia para recarregar nem nada para perder.

## Instalar

```bash
curl -fsSL https://pedropasinn.github.io/cpu-express/install.sh | bash
```

Instala só para o seu usuário, sem senha, depois de conferir a soma SHA-256 do pacote. Abra pelo menu, em **CPU Express**, ou com `ferrovia`.

Para abrir junto com a sessão do Hyprland, ou para remover:

```bash
curl -fsSL https://pedropasinn.github.io/cpu-express/install.sh | bash -s -- --iniciar
curl -fsSL https://pedropasinn.github.io/cpu-express/install.sh | bash -s -- --remover
```

**Precisa de** Linux x86-64, Wayland com `wlr-layer-shell`, `libxkbcommon` e glibc 2.39 ou mais nova. Foi feito e testado no Omarchy (Hyprland). Outros compositores com `wlr-layer-shell` devem funcionar, mas não foram testados. O GNOME não oferece esse recurso.

## Jogar

![A plataforma de Finse, na neve da Noruega, no painel](ferrovia/assets/plataforma.png)

- **Ferrovias.** São 77, com 840 paradas: 16 no Brasil, 33 na Europa e 28 nos Estados Unidos. No mapa, `Enter` abre o atlas; escolha uma linha e o trem muda para lá. O que você fez na outra fica guardado. No norte, neva no inverno.
- **Grande viagem.** No fim de uma linha, o trem entra num túnel e sai em outra ferrovia. O condutor escolhe o caminho e alterna os continentes; no atlas, `r` monta o seu roteiro e `v` faz o trem ficar na linha. Com alguém de nome a bordo ou com reserva, ele não vai embora.
- **Quatro épocas.** Na linha de Curitiba a Paranaguá, alguns túneis dão em outro ano: 1885, os anos 1930, os anos 1960 ou hoje. Mudam o trem, as estações, as ruas, as roupas, os moradores e o som; as montanhas ficam. O condutor passeia pelos anos sozinho; no mapa, `e` escolhe um. Cada parada tem um carimbo por época.
- **Paradas.** O trem encosta na plataforma, e quem vai embarcar espera na porta do seu vagão. Cada parada tem placa, prédio, morador, conversa e lembrança próprios. Escolha quem embarca e toque o sino para partir.
- **Moradores.** São 840 pessoas, cada uma vestida para o seu ofício, com ferramenta, chapéu e jeito próprios.
- **Trem.** A posição de cada vagão conta. O correio quer a locomotiva, o tanque quer a cauda, o dormitório quer distância do barulho.
- **Pessoas.** Cinco personagens, com quatro viagens cada, na linha de Curitiba a Paranaguá. Reserve um lugar e o condutor embarca a pessoa quando passar por ela. No fim da história, ela deixa uma locomotiva.
- **Diário.** O que aconteceu enquanto você trabalhava, com um carimbo de cada parada e um passaporte das 77 ferrovias.
- **Cartão-postal.** O jogo guarda sozinho a vista mais bonita de cada dia.
- **Surpresas.** Alguns acontecimentos são raros e chegam sem aviso.

![Curitiba em 1885, nos anos 1930, nos anos 1960 e hoje](ferrovia/assets/epocas.png)

![Alguns dos moradores](ferrovia/assets/pessoas.png)

![O cartão-postal do dia](ferrovia/assets/postal.png)

![O atlas das ferrovias](ferrovia/assets/atlas.png)

![Placas de algumas paradas](ferrovia/assets/placas.png)

| Tecla | Ação |
| --- | --- |
| Setas e `Enter` | escolher |
| `1` a `6` | trocar de tela |
| `Espaço` | partir |
| `a` | apitar |
| `H` e `L` | mover o vagão escolhido |
| `r`, `v` | no atlas: pôr a linha no roteiro; seguir viagem ou ficar na linha |
| `e` | no mapa da linha de Curitiba a Paranaguá: escolher o ano, ou deixar com o condutor |
| `p` | pausar |
| `m`, `n` | calar tudo; ligar o som também com o painel fechado |
| `Esc` | fechar o painel |

## O computador dentro do jogo

```bash
ferrovia carga cargo build   # engata o comando na cauda até ele terminar
ferrovia projeto .           # transforma um repositório git em ramal
ferrovia strip               # esconde ou mostra a faixa
ferrovia --help              # os outros comandos
```

Um pico de CPU apressa o trem, e memória quase cheia vira tempestade. Cada commit de um ramal assenta um quilômetro de trilho.

**Privacidade.** O jogo não usa a rede. Dos seus projetos, lê só as datas dos commits e a quantidade de versões. O progresso fica em `~/.local/state/cpu-express-ferrovia`, e as preferências (monitor, altura, posição, som) em `~/.config/cpu-express-ferrovia/config.toml`.

## Compilar

Com [Rust](https://rustup.rs) 1.90 ou mais novo e os arquivos de desenvolvimento do `libxkbcommon`:

```bash
git clone https://github.com/pedropasinn/cpu-express
cd cpu-express
./ferrovia/install.sh --compilar
```

| Pasta | O que tem |
| --- | --- |
| [`ferrovia/`](ferrovia) | o jogo |
| [`ferrovia/web/`](ferrovia/web) | o mesmo jogo em WebAssembly, para a página |
| [`omarchy/`](omarchy) | a edição anterior, um roguelite de combate; também é a base de arte, fonte e som |
| [`windows/`](windows) | a primeira edição, para a barra de tarefas do Windows |
| [`docs/`](docs) | a página |

```bash
cd ferrovia
cargo test --release
cargo clippy --release --all-targets -- -D warnings
./empacotar.sh        # pacote de instalação em dist/
./web/publicar.sh     # recompila o jogo da página
```

## Licença

[MIT](LICENSE). Componentes de terceiros em [TERCEIROS.md](TERCEIROS.md). As fontes dos dados das ferrovias também estão lá; alguns quilômetros e altitudes são aproximados. Personagens e serviços são ficção.
