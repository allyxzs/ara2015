[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 2015 — Planificador de Robots de Rehabilitación

![logo](assets/logo.svg)

**Apoya cada paso, mide cada avance.**

## Qué hace

Planifica sesiones con exoesqueletos de rehabilitación y robots de terapia desde asistencia, repeticiones, fatiga y apoyo al equilibrio, con nota de preparación por sesión.

> Ayuda de planificación solamente: no sustituye a fisioterapeutas, médicos ni una prescripción individual de rehabilitación.

Formato de entrada: JSON `{"items":[{"name": "...", `assistance_pct` (Asistencia (%)), `repetitions` (Repeticiones), `fatigue_pct` (Fatiga (%)), `balance_support_pct` (Apoyo al equilibrio (%))}]}`. Each item gets a 0–100 score, a level (`strong`/`steady`/`review`), flags, and minutos estimados de sesión; the summary reports count, average, best item, items needing attention and total derived.

## Captura de pantalla

![print](assets/print.png)

## Demostración (determinística, sin conexión, datos ficticios)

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
   "name": "Caminata con exoesqueleto de marcha",
   "score": 68.8,
   "level": "steady",
   "derived": 31.3,
   "flags": []
  },
  {
   "name": "Robot de terapia de brazo",
   "score": 66.5,
   "level": "steady",
   "derived": 33.2,
   "flags": []
  },
  {
   "name": "Entrenamiento en plataforma de equilibrio",
   "score": 61.5,
   "level": "steady",
   "derived": 25.6,
   "flags": []
  },
  {
   "name": "Guante de rehabilitación de mano",
   "score": 67.0,
   "level": "steady",
   "derived": 35.3,
   "flags": []
  },
  {
   "name": "Cinta con soporte de peso corporal",
   "score": 62.4,
   "level": "steady",
   "derived": 29.4,
   "flags": []
  }
 ],
 "summary": {
  "count": 5,
  "average": 65.2,
  "best": "Caminata con exoesqueleto de marcha",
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

## Pruebas

```bash
make check
```

## Privacidad

Local y privado: el servidor escucha solo en 127.0.0.1:20150, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar, cero dependencias.

## Límites honestos

Las notas son estimaciones ponderadas transparentes de las cuatro entradas, no mediciones. Los valores derivados son estimaciones de planificación; valida con datos reales y profesionales cualificados antes de actuar.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
