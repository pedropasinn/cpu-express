#!/usr/bin/env python3
"""Confere os arquivos de linhas. Uso: dados/conferir.py dados/brasil.txt"""
import re, sys, pathlib
F = (pathlib.Path(__file__).parent / "FORMATO.md").read_text()
pega = lambda t: set(re.search(t + r": (.+)", F).group(1).split())
PREDIOS, PLACAS = pega("Prédios"), pega("Placas")
VISTAS = {"brasil": pega("Vistas do Brasil"), "europa": pega("Vistas da Europa"), "eua": pega("Vistas dos Estados Unidos")}
LETRAS = set("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 .,;:!?()'\"-/%áàâãéêíóôõúçÁÀÂÃÉÊÍÓÔÕÚÇäëïöüÄËÏÖÜèìòùÈÌÒÙîûñÑåÅćńśźýĆŃŚŹÝčšžřěňČŠŽŘĚŇșțȘȚłŁøØ")
LISTAS = [pega(x) for x in ("Cortes", "Roupas", "Baixos", "Chapéus", "Objetos")]
DETALHES = pega("Detalhes")
erros, ids, nomes, lemb = [], set(), {}, set()

def confere(arq):
    regiao, est, linha, emb, ult = None, None, None, None, None
    ls = [(i, l.rstrip()) for i, l in enumerate(pathlib.Path(arq).read_text().splitlines(), 1)]
    ls = [(i, l) for i, l in ls if l.strip() and not l.startswith("#")]
    e = lambda i, m: erros.append(f"{arq}:{i}: {m}")
    def fecha(i):
        if est is not None:
            for c in ("predio", "placa", "morador", "traje", "lembranca", "banca"):
                if c not in est: e(i, f"{est['nome']}: falta {c}")
            if est.get("fala", 0) != 3: e(i, f"{est['nome']}: precisa de 3 falas")
    def texto(i, s, n, o):
        if not s: e(i, f"{o} vazio")
        if len(s) > n: e(i, f"{o} com {len(s)} letras (máximo {n})")
        ruim = set(s) - LETRAS
        if ruim: e(i, f"{o}: a fonte não tem {''.join(sorted(ruim))}")
    def cores(i, v, n):
        if len(v) != n or not all(re.fullmatch("[0-9a-f]{6}", c) for c in v): e(i, f"precisa de {n} cores hexadecimais: {v}")
    n = 0; todas = []
    k = 0
    while k < len(ls):
        i, l = ls[k]; k += 1
        cab, _, r = l.partition(" "); c = [x.strip() for x in r.split("|")]
        if cab == "@linha":
            fecha(i); est = None; ult = None
            if linha and n < 6: e(i, f"{linha}: só {n} estações")
            n = 0; linha = c[0]
            if len(c) != 3 or c[2] not in VISTAS: e(i, "cabeçalho inválido"); continue
            if linha in ids: e(i, "linha repetida")
            ids.add(linha); regiao = c[2]; texto(i, c[1], 24, "nome da linha")
        elif cab == "rota": texto(i, r, 60, "rota")
        elif cab == "nota": texto(i, r, 110, "nota")
        elif cab == "*":
            fecha(i); est = {"nome": c[0]}; n += 1
            if n > 14: e(i, "mais de 14 estações")
            if len(c) != 7: e(i, "estação precisa de 7 campos"); continue
            texto(i, c[0], 18, "nome"); texto(i, c[1], 13, "nome curto")
            try: km, alt, la, lo = map(float, c[2:6])
            except ValueError: e(i, "número inválido"); continue
            if ult is None and km: e(i, "a primeira estação fica no km 0")
            if ult is not None and km <= ult: e(i, "km fora de ordem")
            ult = km
            if c[6] not in VISTAS[regiao]: e(i, f"vista {c[6]} não existe em {regiao}")
        elif cab == "predio":
            v = r.split(); est["predio"] = 1; cores(i, v[1:], 2)
            if v[0] not in PREDIOS: e(i, f"prédio {v[0]} não existe")
        elif cab == "placa":
            v = r.split(); est["placa"] = 1; cores(i, v[1:], 3 if len(v) < 5 else len(v) - 1)
            if v[0] not in PLACAS: e(i, f"placa {v[0]} não existe")
            for _ in range(9):
                if k >= len(ls) or not re.fullmatch(r"[.WKNOGBbCYRPp]{9}", ls[k][1]): e(i, "emblema precisa de 9 linhas de 9 caracteres"); break
                k += 1
        elif cab == "morador": est["morador"] = 1; texto(i, c[0], 28, "morador"); cores(i, c[1].split() if len(c) > 1 else [], 3)
        elif cab == "traje":
            est["traje"] = 1; v = r.split()
            if len(v) < 5: e(i, "traje precisa de 5 palavras, mais os detalhes")
            for p, lista in zip(v, LISTAS):
                if p not in lista: e(i, f"traje: {p} não existe nessa posição")
            for p in v[5:]:
                if p not in DETALHES: e(i, f"traje: detalhe {p} não existe")
            if v[1:2] == ["vestido"] and v[2] not in ("saia", "saialonga"): e(i, "vestido pede saia ou saialonga")
        elif cab == "fala": est["fala"] = est.get("fala", 0) + 1; texto(i, r, 95, "fala")
        elif cab == "lembranca":
            est["lembranca"] = 1; texto(i, c[0], 24, "lembrança"); texto(i, c[1] if len(c) > 1 else "", 75, "conto da lembrança")
            if c[0] in lemb: e(i, f"lembrança repetida: {c[0]}")
            lemb.add(c[0])
        elif cab == "parede": cores(i, r.split(), 1)
        elif cab == "banca": est["banca"] = 1; cores(i, r.split(), 2)
        else: e(i, f"não entendi: {l[:40]}")
    fecha(ls[-1][0])
    if n < 6: e(ls[-1][0], f"{linha}: só {n} estações")

for a in sys.argv[1:]: confere(a)
print("\n".join(erros) or f"certo: {len(ids)} linhas")
sys.exit(bool(erros))
