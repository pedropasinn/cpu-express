# CPU Express: ferrovia

Um trem que acompanha o seu dia no computador, numa faixa na borda da tela. Ele desce e sobe a linha Curitiba–Paranaguá; nas paradas, você decide quem embarca e como o trem é montado. Sem você, o condutor cuida da carga comum e as pessoas esperam.

```bash
cargo build --release
./target/release/ferrovia          # abre a faixa; clique nela para o painel
./target/release/ferrovia --help   # comandos
```

- **Trem:** cada vagão rende conforme a posição. O correio quer a locomotiva, o tanque quer a cauda, o dormitório quer distância.
- **Pessoas:** cinco personagens, quatro viagens cada. Cada um pede algo do trem e deixa uma locomotiva no fim. Em `4 Pessoas` dá para reservar lugar: o condutor ajeita o trem e embarca a pessoa quando passar por ela.
- **Paradas:** a linha inteira leva uns 40 minutos por sentido. Em cada uma das 14 há um morador para conversar, uma lembrança para levar e o sino para partir.
- **Computador:** um pico de CPU apressa o trem, mas uso alto constante não rende mais. Memória acima de 90% vira tempestade. `ferrovia carga cargo build` engata o comando na cauda.
- **Bilhete:** a frente é a vista mais bonita do dia, guardada sozinha; no verso (`Enter`), o relevo é a CPU de cada quarto de hora. `s` salva em Imagens/CPU Express.
- **Som:** toca com o painel aberto. `n` liga o ambiente também com ele fechado, `m` cala tudo.
- **Ramais:** `ferrovia projeto PASTA` transforma um repositório em ramal. Só datas de commits e quantidade de tags são lidas.

Nada usa a rede. Save em `~/.local/state/cpu-express-ferrovia`, preferências em `~/.config/cpu-express-ferrovia`.

As regras (`mundo`, `trem`, `historias`) não conhecem tela; `cena` e `ui` desenham; `wayland` cuida das janelas. A arte é própria: `paisagem` e `quadros` fazem o cenário, `estacoes`, `placas` e `gente` as paradas (o que cada cidade tem de seu está em `paradas`), `comboio` o trem, `momentos` as raridades, `ambiente` o som. Fonte, cores e som vêm de `../omarchy`. Quilômetros da linha: © OpenStreetMap contributors (ODbL). Serviços e personagens são ficção.
