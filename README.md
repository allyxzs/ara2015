[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 2015 — Rehabilitation Robot Planner

![logo](assets/logo.svg)

**Support every step, measure every gain.**

## What it does

Plans rehabilitation exoskeleton and therapy robot sessions from assistance, repetitions, fatigue and balance support, with a readiness score per session.

> Planning aid only: it does not replace physiotherapists, physicians or an individual rehabilitation prescription.

Input format: JSON `{"items":[{"name": "...", `assistance_pct` (Assistance (%)), `repetitions` (Repetitions), `fatigue_pct` (Fatigue (%)), `balance_support_pct` (Balance support (%))}]}`. Each item gets a 0–100 score, a level (`strong`/`steady`/`review`), flags, and estimated session minutes; the summary reports count, average, best item, items needing attention and total derived.

## Screenshot

![print](assets/print.png)

## Demo (deterministic, offline, fictional data)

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
   "name": "Gait exoskeleton walk",
   "score": 68.8,
   "level": "steady",
   "derived": 31.3,
   "flags": []
  },
  {
   "name": "Arm therapy robot",
   "score": 66.5,
   "level": "steady",
   "derived": 33.2,
   "flags": []
  },
  {
   "name": "Balance platform training",
   "score": 61.5,
   "level": "steady",
   "derived": 25.6,
   "flags": []
  },
  {
   "name": "Hand rehabilitation glove",
   "score": 67.0,
   "level": "steady",
   "derived": 35.3,
   "flags": []
  },
  {
   "name": "Treadmill with body-weight support",
   "score": 62.4,
   "level": "steady",
   "derived": 29.4,
   "flags": []
  }
 ],
 "summary": {
  "count": 5,
  "average": 65.2,
  "best": "Gait exoskeleton walk",
  "caution": 0,
  "total_derived": 154.8
 }
}
```

## Score chart

![grafico](assets/grafico.svg)

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2015","porta":20150}`
- `GET /api/demo` → demo analysis JSON
- `POST /api/plan` with the input JSON above → analysis JSON

The web UI is fully trilingual (EN/PT/ES selector, preference saved in localStorage, English by default).

## Tests

```bash
make check
```

## Privacy

Local and private: the server binds only to 127.0.0.1:20150, no external network, no CDN, no telemetry, standard library only, zero dependencies.

## Honest limits

Scores are transparent weighted estimates from the four inputs, not measurements. Derived values are planning estimates; validate with real data and qualified professionals before acting.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
