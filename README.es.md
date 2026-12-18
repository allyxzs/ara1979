# ara1979 · Apple and Orchard Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Variedad, almacenamiento y uso — el cuaderno del huerto que mantiene las manzanas crujientes.**

## Qué hace

Planifica almacenamiento y uso de manzanas de diez variedades: semanas estimadas de guarda en nevera, bodega o ambiente, cada cuánto revisar el deterioro, estimación de manzanas, perfil de dulzor/acidez y adecuación de la variedad para comer, hornear, salsa o sidra, con cautelas de cuaderno de huerto (etileno, una manzana podrida, Bramley solo para cocinar).

## Demo (determinista, sin conexión)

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

![Captura](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1979 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1979 serve        # http://127.0.0.1:19790
./bin/ara1979 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1979","porta":19790}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/orchard` | cálculo principal, cuerpo JSON como `exemplo/apples.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Las semanas de guarda suponen fruta sana, sin golpes, cosechada en su punto y mantenida fresca, oscura y húmeda: las condiciones caseras varían mucho, así que revisa con regularidad y retira enseguida cualquier manzana blanda o con moho (una manzana podrida sí arruina el lote). Lava las manzanas antes de comer. Para sidra, sigue un proceso probado y seguro; la fermentación salvaje es impredecible. Son estimaciones, no certificación de seguridad alimentaria.

## Licencia

MIT © 2026 allyxzs.
