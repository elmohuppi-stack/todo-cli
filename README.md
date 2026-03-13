# ToDo CLI (Rust)

Kleines Lernprojekt fuer den Rust-Einstieg mit den wichtigsten Sprach-Features:

- Structs und Enums
- Pattern Matching mit `match`
- Fehlerbehandlung mit `Result` und `Option`
- Module und klare Code-Struktur
- Persistenz ueber JSON-Datei

## Voraussetzungen

- Rust + Cargo installiert

Pruefen:

```bash
rustc --version
cargo --version
```

## Start

```bash
cargo run -- help
```

## Befehle

Task anlegen:

```bash
cargo run -- add "Rust lernen"
```

Alle Tasks anzeigen:

```bash
cargo run -- list
```

Task als erledigt markieren:

```bash
cargo run -- done 1
```

Task loeschen:

```bash
cargo run -- delete 1
```

## Datenspeicherung

Die Aufgaben werden in `todos.json` im Projektordner gespeichert.

Beispiel:

```json
[
  {
    "id": 1,
    "title": "Rust lernen",
    "done": false
  }
]
```

## Projektstruktur

- `src/main.rs`: App-Start, Kommando-Ausfuehrung, Fehlerbehandlung
- `src/commands.rs`: Command-Enum und CLI-Parsing
- `src/models.rs`: Datenmodell (`Task`)
- `src/storage.rs`: Laden/Speichern von JSON

## Lernuebungen (naechste Schritte)

- Unit-Tests fuer Command-Parsing schreiben
- Befehl `update <id> <title>` hinzufuegen
- Filter `list --open` und `list --done` einbauen
- Prioritaet und Faelligkeitsdatum im Modell erweitern
