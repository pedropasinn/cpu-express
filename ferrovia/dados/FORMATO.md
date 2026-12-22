# Formato das linhas

Os arquivos entram no programa por `src/linha.rs`; `python3 dados/conferir.py dados/*.txt` acusa os erros. Cada linha férrea é um bloco `@linha` seguido das suas estações, na ordem da via. Linhas em branco e linhas começadas por `#` são ignoradas. `|` separa campos.

```
@linha vitoria-minas | Vitória a Minas | brasil
rota Do porto de Vitória às montanhas de Minas
nota O trem de passageiros roda todos os dias desde 1907.

* Cariacica | Cariacica | 0 | 12 | -20.33 | -40.36 | litoral
predio sobrado e9b09c b0553f
placa azulejo 2f5fb0 f4f0e2 ffffff
...YYY...   <- 9 linhas de 9 caracteres, só os caracteres
morador Dona Ivete, doceira | c4573f a86c48 2b2320
traje coque avental saia lenco cesto idoso brinco
fala Uma frase.
fala Outra frase.
fala Mais uma.
lembranca Panelinha de barro | Preta, brilhante, do tamanho de um polegar.
banca 2f6655 b0764c
```

Campos da estação (`*`): nome | nome curto (até 13 letras) | km real desde o início | altitude em metros | latitude | longitude | vista do trecho **que começa aqui** e vai até a próxima (a última estação repete a anterior).

- `predio`: tipo, cor da parede, cor do telhado.
- `placa`: forma, cor do fundo, cor da borda, cor da letra. As nove linhas seguintes são o emblema 9×9 da cidade.
- `morador`: nome e ofício | cor da roupa, da pele e do cabelo.
- `traje`: como a pessoa se veste, na ordem corte, roupa, baixo, chapéu, objeto e, no fim, quantos detalhes quiser (ou nenhum). Só palavras das listas abaixo. Tem de combinar com o ofício, a idade e o lugar, e variar dentro da linha.
- `banca`: cor do toldo, cor da mercadoria.

Emblema: `.` vazio, `W` branco, `K` preto, `N` marrom, `O` laranja, `G` verde, `B` azul, `b` azul-claro, `C` cinza, `Y` amarelo, `R` vermelho, `P` roxo, `p` lilás. Um símbolo só, reconhecível a nove pixels, próprio daquela cidade (um caju, uma ponte, um sino), centralizado.

Prédios: gare tijolo madeira toras posto mirante capela chale hera caiada sobrado palafita tabuas neoclassica abobada torre missao enxaimel moderna adobe castelo cupula

Placas: petitpave tijolo lambrequim tora fio cascata rebites montanha trama barco azulejo tabuas bandeira cordame lisa esmalte neon ferro neve estrela

Cortes: curto repartido careca cacheado black longo rabo coque trancas chanel ondulado espetado

Roupas: camisa camiseta listrada xadrez casaco paleto colete jardineira avental sueter uniforme jaleco poncho vestido

Baixos: calca saia saialonga bermuda botas

Chapéus: nada palha boina quepe bone feltro gorro couro cozinheiro lenco cowboy capacete

Objetos: nada mala sacola jornal cesto lanterna violao camera livro bengala chave vara flores xicara sanfona remo pao relogio binoculo pincel tecido martelo vassoura bandeira guardachuva peixe

Detalhes: oculos barba bigode cavanhaque brinco cachecol suspensorio gravata sardas idoso crianca alto baixinho largo

(`baixo` escolhe a perna; `idoso` curva um pouco e clareia; `crianca` diminui; `vestido` pede `saia` ou `saialonga`; `couro` é o chapéu do vaqueiro.)

Vistas do Brasil: metropole planalto pinhais serra represa cascata abismo pico rio varzea arrozal mangue litoral praia cerrado sertao pampa pantanal amazonia minas canavial cafezal

Vistas da Europa: metropole cidadela alpes lagoalpino bocage vinhedo planicie taiga mediterraneo charneca floresta abismo rio serra represa varzea pico cascata arrozal pradaria

Vistas dos Estados Unidos: metropole deserto rochosas pradaria milharal outono pantano sequoias pacifico floresta abismo rio cidadela taiga lagoalpino serra represa varzea cascata bocage
