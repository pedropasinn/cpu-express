# CPU Express: ferrovia

Como instalar e jogar está no [README principal](../README.md).

As regras (`mundo`, `trem`, `historias`) não conhecem tela; `cena` e `ui` desenham; `wayland` cuida das janelas. `paisagem` e `quadros` fazem o cenário; `estacoes`, `placas` e `gente`, as paradas; `paradas` diz o que cada cidade tem de seu; `comboio` desenha o trem, `momentos` as raridades e `ambiente` faz o som. Fonte, cores e efeitos vêm de `../omarchy`.

`cargo run --release --example vida -- pasta` desenha as paradas, o painel e os momentos raros sem abrir janela; `vitrine` refaz as imagens do README e da página.
