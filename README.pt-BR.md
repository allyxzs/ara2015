[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 2015 — Planejador de Robôs de Reabilitação

![logo](assets/logo.svg)

**Apoie cada passo, meça cada ganho.**

## O que faz

Planeja sessões com exoesqueletos de reabilitação e robôs de terapia a partir de assistência, repetições, fadiga e apoio ao equilíbrio, com nota de preparo por sessão.

> Auxílio de planejamento apenas: não substitui fisioterapeutas, médicos ou prescrição individual de reabilitação.

Formato de entrada: JSON `{"items":[{"name": "...", `assistance_pct` (Assistência (%)), `repetitions` (Repetições), `fatigue_pct` (Fadiga (%)), `balance_support_pct` (Apoio ao equilíbrio (%))}]}`. Each item gets a 0–100 score, a level (`strong`/`steady`/`review`), flags, and minutos estimados de sessão; the summary reports count, average, best item, items needing attention and total derived.

## Captura de tela

![print](assets/print.png)

## Demonstração (determinística, offline, dados fictícios)

```bash
./bin/ara2015 demo
./bin/ara2015 plan exemplo/items.json
./bin/ara2015 grafico assets/grafico.svg
./bin/ara2015 serve   # http://127.0.0.1:20150
./bin/ara2015 --version
```

```json
{
 "agent": "ara2015",
 "date": "2026-12-18",
 "items": [
  {
   "name": "Caminhada com exoesqueleto de marcha",
   "score": 68.8,
   "level": "steady",
   "derived": 31.3,
   "flags": []
  },
  {
   "name": "Robô de terapia de braço",
   "score": 66.5,
   "level": "steady",
   "derived": 33.2,
   "flags": []
  },
  {
   "name": "Treino em plataforma de equilíbrio",
   "score": 61.5,
   "level": "steady",
   "derived": 25.6,
   "flags": []
  },
  {
   "name": "Luva de reabilitação de mão",
   "score": 67.0,
   "level": "steady",
   "derived": 35.3,
   "flags": []
  },
  {
   "name": "Esteira com suporte de peso corporal",
   "score": 62.4,
   "level": "steady",
   "derived": 29.4,
   "flags": []
  }
 ],
 "summary": {
  "count": 5,
  "average": 65.2,
  "best": "Caminhada com exoesqueleto de marcha",
  "caution": 0,
  "total_derived": 154.8
 }
}
```

## Gráfico de notas

![grafico](assets/grafico.svg)

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2015","porta":20150}`
- `GET /api/demo` → demo analysis JSON
- `POST /api/plan` with the input JSON above → analysis JSON

The web UI is fully trilingual (EN/PT/ES selector, preference saved in localStorage, English by default).

## Testes

```bash
make check
```

## Privacidade

Local e privado: o servidor escuta só em 127.0.0.1:20150, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão, zero dependências.

## Limites honestos

As notas são estimativas ponderadas transparentes das quatro entradas, não medições. Valores derivados são estimativas de planejamento; valide com dados reais e profissionais qualificados antes de agir.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
