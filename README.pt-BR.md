# ara1979 · Apple and Orchard Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Variedade, armazenamento e uso — o caderno do pomar que mantém maçãs crocantes.**

## O que faz

Planeja armazenamento e uso de maçãs de dez variedades: semanas estimadas de guarda em geladeira, adega ou ambiente, de quanto em quanto tempo conferir deterioração, estimativa de maçãs, perfil de doçura/acidez e adequação da variedade para comer, assar, molho ou cidra, com cautelas de caderno de pomar (etileno, uma maçã podre, Bramley só para cozinhar).

## Demo (determinística, offline)

```bash
./bin/ara1979 demo
./bin/ara1979 orchard exemplo/apples.json
```

```json
{
  "variety": "fuji",
  "storage_weeks": 9,
  "check_every_days": 7,
  "apples_estimate": 28,
  "sweetness": 5,
  "acidity": 2,
  "suitability": "excellent",
  "warnings": ["ethylene", "one_bad_apple", "wash"]
}
```

![Print](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1979 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1979 serve        # http://127.0.0.1:19790
./bin/ara1979 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1979","porta":19790}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/orchard` | cálculo principal, corpo JSON como `exemplo/apples.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

As semanas de guarda supõem fruta sã, sem machucados, colhida na maturidade certa e mantida fresca, escura e úmida — condições domésticas variam muito, então confira regularmente e retire na hora qualquer maçã mole ou mofada (uma maçã podre realmente estraga o lote). Lave as maçãs antes de comer. Para cidra, siga um processo testado e seguro; fermentação selvagem é imprevisível. São estimativas, não certificação de segurança alimentar.

## Licença

MIT © 2026 allyxzs.
