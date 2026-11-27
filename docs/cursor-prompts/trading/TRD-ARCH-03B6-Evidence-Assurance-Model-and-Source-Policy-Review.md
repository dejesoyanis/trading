# TRD-ARCH-03B.6 — Evidence Assurance Model & Source Policy Review

## 0. Auftrag und Autorisierung
Der Nutzer hat IBKRSRCQ-01 Variante C als Ausarbeitungsrichtung gewählt. Keine Ratifikation, keine Änderung oder Supersession von ARCH-DEC-49, keine neue ARCH-DEC-ID. ARCH-DEC-63 bleibt frei, sofern Preflight dies bestätigt. Ausschliesslich lokale Architekturarbeit und dokumentationsbezogene Tests. Alle E0-Netzwerkaktionen sowie E1–E4 STOP für diesen Auftrag. Keine externen Abrufe, auch keine öffentlichen Dokumente, GitHub, DNS-Probes, Remote-CI, Brokerzugriffe, Kontoanmeldung, Orders, Fault Injection, wirtschaftliche Buchung, Risk Release, OMS-Transition, Runtime-Implementierung, Migration, kanonisches Schema oder Wire-Contract. Kein Push. Historische Autorisierungen bleiben historisch; sie werden nicht erneut ausgeübt.

## 1. Preflight und Quellen
Prüfe clean main, HEAD, Parent, Commit-Subject und Vorgängerbericht docs/architecture/TRD-ARCH-03B.5.3-report.md. Erwarteter Subject: TRD-ARCH-03B.5.3: Adjudicate Official IBKR Source Independence; erwarteter Parent 8bc8b42a8a8b758951c6d6782f4efc3e3290d028. FINAL_HEAD des Vorgängers wurde nicht übermittelt: tatsächlichen Hash ermitteln, nicht erfinden. Bei Abweichung STOP ohne reset/stash. Lies die tatsächlichen ARCH-DEC-01..62, insbesondere 49–62, CR-B01/04, E0–E4-Protokoll, ADFR, Registry, Claim-/Szenario-Register, alle 03B5.*-Berichte und Adjudication-/Custody-Artefakte. Erfasse Pfad, Abschnitt, SHA-256 und Bytes. Keine neue externe Quelle. Unbekannte Referenzen als NOT_ESTABLISHED markieren. Schütze historische Dateien bytegenau.

Baseline laut Bericht: 29 Primärdokumente, 0 Paare, 13 dokumentierte Claims von 27, 43 nicht ausgeführte Szenarien; alle Dokumentversionen UNRECORDED; sieben GitHub-Anfragen mit 404, keine neuen Quellen. 143 Rust-Tests bestanden, 1 ignoriert, 21 Python-Tests bestanden. Archivhash c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e. Prüfe lokale Verfügbarkeit; fehlende Bytes sind ARCHIVED_BYTES_NOT_AVAILABLE, kein Integritätspass. 404 ist kein Nachweis, dass andere Hosts helfen. HEAD-Zeitstempel fehlt historisch; nicht nachtragen als beobachteten Fakt.

## 2. Konzeptionelles Modell (DRAFT, NON_RUNTIME_NON_WIRE)
Definiere E=(A,I,V,D,C,B), jeweils mit Status, Belegreferenzen, Scope, Bewertungszeitpunkt, Policy-Version, Gegenbelegen und Begründung. Trenne Artefakt-, Quellenpaar-, Claim- und Beobachtungsebene: A/I/V primär artefaktbezogen, D paarbezogen, C/B claim- und scopebezogen. Kein implizites Übertragen zwischen Ebenen. Entwerfe folgende Zustände, ohne sie zu ratifizieren:
- A: UNKNOWN, ESTABLISHED, REJECTED; TLS/HTTP allein reichen nicht für Urheberschaft.
- I: UNCHECKED, HASH_VERIFIED, MISMATCH, BYTES_UNAVAILABLE; Hash beweist nicht Wahrheit oder Herkunft.
- V: UNKNOWN, PINNED, CONFLICTING; Dokumentversion, API-Version und Laufzeit-Tupel getrennt. Ein Git-Commit allein beweist keine Zuordnung zur publizierten Seite.
- D: UNKNOWN, NONE, INDEPENDENT_PATH, REJECTED; gerichtete Provenienzbeziehungen und gemeinsame Upstream-Abhängigkeit dokumentieren.
- C: UNKNOWN, SINGLE_SOURCE, SAME_AUTHOR_CORROBORATED, INDEPENDENT_AUTHOR_CORROBORATED, CONTRADICTED; getrennte Beschaffung ist keine unabhängige Autorenschaft.
- B: NOT_EXECUTED, INCONCLUSIVE, VERIFIED_WITHIN_SCOPE, CONTRADICTED; keine universelle Garantie aus endlichen Tests.
Ergänze separate Verfügbarkeit, Aktualität, Konfliktstatus, Reviewstatus und Autorisierung. Keine numerische Gesamtnote, keine Kompensation fehlender Dimensionen. Keine globale Rangordnung. Definiere dreistellige Prädikate TRUE/FALSE/UNKNOWN; positive Policy-Eignung nur wenn alle Pflichtprädikate TRUE und keine blockierenden Konflikte vorliegen. Eignung ist niemals operative Autorisierung. Explizite Negativbeispiele und Wahrheitstabelle für UNKNOWN, Konflikte, fehlende Bytes, stale scope, fehlende Freigabe. Keine produktive Engine implementieren.

## 3. Verwendungszwecke und Policy-Matrix
Entwirf getrennte Mindestanforderungen für RESEARCH_REFERENCE, DOCUMENTARY_ASSERTION, E0_COMPLETION, OFFLINE_FIXTURE_DESIGN, EMPIRICAL_TEST_PLANNING, CLAIM_RATIFICATION, OPERATIONAL_AUTHORIZATION. Unterscheide Vorschlag und aktuell bindende Policy. Unter aktueller ARCH-DEC-49 bleiben unpaarige Quellen für E0-Abschluss/E4-Zitierung unzureichend; Rechercheverwendung ist nicht Ratifikation. E1–E4 bleiben STOP, selbst wenn hypothetische Kriterien erfüllt sind. Empirische Beobachtung kann Dokumentationskonflikt sichtbar machen, aber nicht automatisch auflösen. Für Identität, Snapshot-Abdeckung, Unknown Send, Corrections/Busts, Writer Isolation, wirtschaftliche Finalität und Risk Release separate notwendige Nachweise und Nicht-Schlussfolgerungen beschreiben. Keine API-Namen erfinden, keine Leseoperation genehmigen.

## 4. Entscheidungsfragen (alle USER_DECISION_PENDING)
IBKRSRCQ-01 C als USER_SELECTED_FOR_DESIGN_ONLY dokumentieren. Für EAMQ-01..12 jeweils Problem, bindende Quellen, mindestens drei klar unterscheidbare Alternativen (A/B/C), Vor-/Nachteile, Empfehlung mit Begründung, Konflikte, Migrationsfolgen, betroffene Claims/Szenarien, negative Tests und explizite Nicht-Autorisierung ausarbeiten. Keine Auswahl im Namen des Nutzers. Alternativen, die bestehende Regeln ändern, als REQUIRES_EXPLICIT_SUPERSESSION markieren; unzulässige Varianten als CONFLICTS_WITH_BINDING_POLICY.
01 Granularität: Dokument allein vs Claim allein vs typisierte Artefakt/Paar/Claim/Beobachtung mit Scope.
02 Zustandsmodell: binär vs dreiwertig vs dimensionale Zustände plus dreiwertige Policy-Prädikate.
03 Authentizität: Hostsignal vs verifizierte Provenienzkette vs zusätzliche unabhängige Review-Evidenz.
04 Versionsbindung: Dokumenthash allein vs explizite Release-/Commit-Zuordnung vs getrennte Dokument-, Publikations- und Laufzeitversion mit nachgewiesener Beziehung.
05 Beschaffungsunabhängigkeit: getrennte Autoren vs getrennte offizielle Distributionspfade (auch gemeinsamer Upstream) vs expliziter Provenienzgraph mit getrennten Dimensionen; keine automatische Anerkennung des GitHub-Kandidaten.
06 ARCH-DEC-49 Zukunft: unverändert als Pflichtgate vs eng definierte Zweitkopienregel mit expliziter Supersession vs zweckabhängige Policy mit expliziter Supersession und strengen Freigabeschwellen. Auswirkungen auf E0/E4 exakt benennen; keine stillschweigende Lockerung.
07 Konflikte: blockieren alle betroffenen Zwecke vs scopebezogene Quarantäne vs scopebezogene Quarantäne mit append-only Adjudication und konservativer Eskalation.
08 Aktualität: ereignisbasierte Revalidierung vs zusätzliche zeitbasierte Review vs zweckabhängige Revalidierung; ARCH-DEC-60 beachten, keine Kadenz erfinden.
09 Custody: lokales Archiv vs redundante externe Sicherung vs definierte Custody-Policy (Verschlüsselung, Restore, Verantwortlichkeit, Retention); keine Speicherung oder Übertragung jetzt.
10 Empirische Evidenz: einzelne Beobachtung vs wiederholbare scoped Szenarien vs reproduzierbare Evidenzpakete mit expliziten Oracle-Grenzen und Gegenbelegen.
11 Governance: separate manuelle Review vs rollenbasierte Review vs versionierte Policy-/Review-/Autorisierungsnachweise; ARCH-DEC-62 und keine Selbstfreigabe zwingend.
12 Migration: historisches Modell beibehalten vs parallele Draft-Projektion vs versionierte append-only Projektion mit späterer expliziter Ratifikation; keine historischen Status überschreiben.

## 5. Traceability und Fallstudien
Erstelle vollständige Zuordnung 29 Primär-IDs, 27 Claim-IDs und 43 Szenario-IDs anhand der lokalen Register. Keine neuen Fakten, keine Aufwertung. Illustrative Draft-Einstufung nur mit konkreten Belegen; UNKNOWN wenn nicht belegbar. Für alle 29 bleibt SECOND_COPY_PENDING, ARCH-DEC-49 false. 13 dokumentierte Claims bleiben nicht empirisch verifiziert; alle 27/43 NOT_EXECUTED und EXTERNAL_EVIDENCE_PENDING. Behandle mindestens: same-URL repeat, content negotiation, offizieller Upstream ohne Version, 404, fehlendes Archiv, widersprüchliche orderId/permId-Sätze, Execution-Zeitfenster, read-side effects, unbekannter Send, lokale Epoch ohne externes Fencing. Zeige jeweils welche Dimension betroffen ist und welche Folgerung verboten bleibt. XC-01, XC-08-IBKR, XC-02-PRED, XC-03-MATRIX, operativer XC-04 bleiben OPEN. 78 ADFR NOT_VERIFIED, Supersession ADFR-CROSS-005 -> ADFR-CR-B10-001 unverändert. Registry SKELETON_NOT_CANONICAL, part_b=NO-GO, live_trading_authorized=false, broker_uniqueness_evidence=EVIDENCE_PENDING.

## 6. Artefakte
Unter contracts/verification-plans/ TRD-ARCH-03B6-evidence-assurance-model.md, -policy-matrix.md, -source-policy-conflict-review.md, -approval-requests.md, -draft-traceability.json (NON_RUNTIME_NON_WIRE, keine kanonischen Typen). Append-only README/Traceability-Verweise, keine bestehenden Entscheidungsdateien oder Register ändern. Archiv dieses exakten Prompts unter docs/cursor-prompts/trading/. Bericht docs/architecture/TRD-ARCH-03B.6-report.md. Keine produktiven src-Dateien, Cargo-Manifeste, Lockfiles, Migrationen, Schemas oder Runtime-Tools ändern. Dokumentationstests in bestehender Teststruktur; notwendige Test-Allowlist nur minimal und begründet.

## 7. Regressionstests
Prüfe vollständige eindeutige IDs, alle 12 Fragen pending, IBKRSRCQ-01 nur Ausarbeitungsrichtung, keine ARCH-DEC-63, keine Supersession. Teste UNKNOWN Pflichtprädikat, widersprüchliche Evidenz, gleicher URL, gleiche Autorenschaft, ungebundene Version, fehlende Bytes, Scope-Wechsel, fehlende separate Autorisierung; kein positiver operativer Status. Prüfe geschützte Hashes und historische Status. Teste keine Netzwerkaktionen; dokumentiere tatsächliche Grenzen der Prüfung, nicht behaupten dass ein Test allein Netzwerkfreiheit beweist. Nutze nur synthetische Offline-Fixtures und vorhandene lokale Daten. Cargo mit --offline --locked, bei fehlenden Abhängigkeiten BLOCKED statt Netzwerk. Befehle einzeln: cargo fmt --all -- --check; cargo check --workspace --locked --offline; cargo test --workspace --locked --offline; cargo clippy --workspace --all-targets --locked --offline -- -D warnings; python -m unittest tools.research.test_archive_custody tools.research.test_e0_doc_scope tools.research.test_independence_rules. Keine Installation, kein Remote CI. Ignorierten PostgreSQL-Test separat ausweisen.

## 8. Zwölf Acceptance-Gates
| Gate | PASS-Bedingung |
|---|---|
| A03B6-G01 | Clean baseline, Vorgänger und Quellen geprüft |
| A03B6-G02 | Geschützte Dateien und historische Hashes unverändert |
| A03B6-G03 | Keine Netzwerkaktion, keine Stufenfreigabe oder Runtime-Änderung |
| A03B6-G04 | Dimensionen, Ebenen, Scope und Zustände formal beschrieben |
| A03B6-G05 | Zweck-Policy, UNKNOWN und Konflikte fail-closed; Autorisierung separat |
| A03B6-G06 | ARCH-DEC-49 Konflikt und mögliche Supersession ausdrücklich dargestellt, nicht beschlossen |
| A03B6-G07 | 12 vollständige offene Entscheidungsfragen mit Alternativen und Empfehlungen |
| A03B6-G08 | 29/27/43 Traceability vollständig, keine Aufwertung |
| A03B6-G09 | Custody, Version, Provenienz und empirische Grenzen korrekt |
| A03B6-G10 | Negative Regressionstests und Schutzinvarianten erfüllt |
| A03B6-G11 | Offline-Testausgänge, Counts, Ignored und Blocker ehrlich dokumentiert |
| A03B6-G12 | Bericht/Prompt archiviert, genau ein lokaler Commit, clean, kein Push |
PASS bedeutet ausschliesslich vollständiger Designentwurf, nicht Erfüllung von ARCH-DEC-49. PARTIAL bei fehlenden Quellen/Tests/Entwurfsbestandteilen, FAIL bei Sicherheitsverletzung oder falscher Evidenz. Keine künstlichen PASS.

## 9. Abschluss und Git
Bericht mit Baseline/Final HEAD (finaler Hash in Cursor-Ausgabe), Branch, Status, Dateiliste, Quellenhashes, Gate-Tabelle, Testcounts, Blockern, Entscheidungen ohne Nutzervorgabe, offenen Fragen, tatsächlicher Netzwerkaktivität und unveränderten STOP-Flags. Genau ein lokaler Commit: `TRD-ARCH-03B.6: Design Evidence Assurance Model and Review Source Policy`. Kein Push. Bei Sicherheitsverletzung STOP und keine automatische Reparatur oder Commit. Keine nächste Phase beginnen. Nutzer erhält die vollständigen Approval Requests zur Auswahl; Ratifikation ausschliesslich in späterem Auftrag.
