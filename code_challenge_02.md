# 🧩 CODE CHALLENGE 02 : "Agrégateur de Métriques en Temps Réel"

## 🎯 Objectif général

Construire un système d'agrégation qui :

- reçoit un flux de métriques brutes (événements)
- groupe les métriques par fenêtre temporelle (time window)
- calcule des statistiques par fenêtre
- détecte les anomalies simples
- émet les résultats agrégés

**🔔 Important** : Les métriques arrivent **dans l'ordre chronologique** (triées par timestamp). Tu peux détecter qu'une fenêtre est terminée dès qu'un événement d'une fenêtre suivante arrive.

Tu peux imaginer ça comme un **mini‑système de monitoring**, mais tu restes libre dans la structure.

---

## 📥 Format d'entrée

Chaque métrique est une ligne de texte du type :

```
metric=cpu_usage;host=server01;value=45.2;ts=2026-02-04T10:00:00Z
metric=memory_usage;host=server01;value=78.5;ts=2026-02-04T10:00:05Z
metric=cpu_usage;host=server02;value=92.1;ts=2026-02-04T10:00:03Z
```

### Les clés possibles

- `metric` → nom de la métrique (string)
- `host` → identifiant du serveur (string)
- `value` → valeur numérique (f64)
- `ts` → timestamp ISO8601

⚠️ Certaines lignes peuvent être invalides ou contenir des valeurs absurdes.

---

## 📤 Format de sortie

Un flux de fenêtres agrégées :

```rust
Result<AggregatedWindow, AggregationError>
```

où :

```rust
AggregatedWindow {
    metric_name: String,
    host: String,
    window_start: chrono::DateTime<Utc>,
    window_end: chrono::DateTime<Utc>,
    stats: Stats,
    anomaly: Option<AnomalyType>,
}

Stats {
    count: usize,
    min: f64,
    max: f64,
    avg: f64,
    sum: f64,
}

enum AnomalyType {
    Spike,      // valeur > 2x moyenne
    Drop,       // valeur < 0.5x moyenne
    Missing,    // pas de données pendant la fenêtre
}
```

---

## 🧠 Contraintes / Attentes

### Tu dois

- utiliser ta méthodologie complète
- penser en **fenêtres temporelles** (par exemple : fenêtres de 10 secondes)
- gérer les événements **hors ordre** (un événement peut arriver en retard)
- calculer des **statistiques de base** (min, max, avg, count, sum)
- détecter des **anomalies simples**
- fermer/émettre une fenêtre après un timeout ou quand elle est complète

### Tu es libre sur

- la taille des fenêtres (10s, 30s, 1min…)
- la définition précise des anomalies
- la structure interne des buffers
- l'utilisation d'async ou de threads

---

## 🧪 Cas particuliers à gérer

- ligne vide
- clé manquante
- valeur non numérique ou négative
- timestamp mal formé
- multiples métriques/hosts dans le même flux
- valeurs extrêmes (NaN, Infinity)

---

## 🦾 Ce que j'évaluerai (comme un interviewer senior)

### ✔️ Clarté du récit
Est‑ce que tu racontes le système comme un flux d'agrégation avec des fenêtres qui se ferment.

### ✔️ Gestion du temps
Comment tu détectes qu'une fenêtre est terminée et doit être traitée.

### ✔️ Structure du workflow
Les étapes sont‑elles logiques : parsing → buffering → agrégation → détection → émission.

### ✔️ Pseudocode
L'algorithme de fenêtrage est‑il clair et déterministe.

### ✔️ Rust idiomatique
- `struct` / `enum`
- `Result` / `Option`
- collections appropriées (`HashMap`, `BTreeMap`…)
- gestion du temps propre
- ownership clair
- erreurs bien définies

### ✔️ Pensée systèmes
Est‑ce que tu penses en termes de systèmes distribués, de streaming, d'agrégation.

### ✔️ Communication
Tu expliques comme un architecte qui comprend les enjeux métier.

---

## 🎁 Bonus (optionnel)

- Gérer plusieurs types de métriques simultanément
- Permettre des fenêtres glissantes (sliding windows)
- Implémenter une stratégie de back‑pressure
- Ajouter des tests unitaires pour les cas limites

---

## 🦆 À ton tour, petit canard !

Montre‑moi ta méthodo en action sur ce système d'agrégation.

### Envoie‑moi

1. Ton **récit naturel** (comment tu vois le système vivre)
2. Ton **workflow** (les grandes étapes)
3. Ton **pseudocode** (l'algorithme de fenêtrage et d'agrégation)
4. Ton **Rust** (l'implémentation idiomatique)

Et je te ferai un retour détaillé comme un senior engineer, avec :

- ✅ ce qui est excellent
- 💡 suggestions d'amélioration
- 🎯 conseils pour impressionner en entretien
- 🐛 pièges évités ou à éviter

**Je t'attends, prêt à évaluer ton système d'agrégation ! 🚀**
