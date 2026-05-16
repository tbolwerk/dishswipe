# 🍽 DishSwipe — Household Meal Planner

A Tauri 2 mobile app for the De Vries household. Swipe, match, plan, shop, and cook together.

## Features

- **Swipe to discover** — Tinder-style dish voting for each household member
- **Week planning** — Visual week overview with matched meals
- **Smart grocery list** — Auto-generated from matched dishes, grouped by category or store
- **Store linking** — Pin each ingredient to Dutch supermarkets (AH, Jumbo, Lidl, Plus, Aldi) with aisle info
- **Cooking mode** — Full-screen step-by-step guide with built-in timers
- **AI recipe import** — Paste any URL or recipe text; Claude extracts the structure automatically
- **Add recipes** — Full recipe editor with ingredients, steps, timers, and store links
- **Ratings** — Star ratings per household member after cooking
- **Budget tracker** — Weekly food budget with per-meal cost breakdown
- **Preferences** — Per-member dietary restrictions and allergy warnings

## Tech Stack

- **Frontend**: Single-file HTML/CSS/JS (no build step needed)
- **Native shell**: Tauri 2 (Rust)
- **Target**: iOS 16+ (primary), Android, Desktop
- **Fonts**: Cormorant Garamond + Nunito (Google Fonts)
- **AI**: Anthropic Claude API (claude-sonnet-4-20250514) for recipe import

## Project Structure

```
dishswipe/
├── package.json
├── src/
│   └── index.html          ← entire frontend (HTML/CSS/JS)
└── src-tauri/
    ├── Cargo.toml
    ├── build.rs
    ├── tauri.conf.json
    ├── capabilities/
    │   └── default.json
    └── src/
        ├── main.rs
        └── lib.rs          ← save_data / load_data Tauri commands
```

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) 18+
- [Tauri CLI v2](https://tauri.app/start/prerequisites/)
- For iOS: Xcode 15+, Apple Developer account, `ios-deploy`

### Install & Run

```bash
# Install JS dependencies
npm install

# Run in browser (no Rust needed)
npm run preview

# Run desktop dev mode
npm run dev

# Run on iOS simulator
npm run ios:dev

# Build iOS release
npm run ios:build
```

### iOS Setup

1. Open `src-tauri/tauri.conf.json`
2. Replace `"YOUR_TEAM_ID"` with your Apple Developer Team ID
3. Run `tauri ios init` to initialize the Xcode project
4. Open the generated `.xcodeproj` and configure signing

### AI Recipe Import

The AI import feature calls the Anthropic Claude API directly from the frontend.
Enter your `sk-ant-...` API key in the app (it's stored locally via localStorage and never sent to our servers).

## Configuration

### Budget
Set your weekly food budget in the Plan tab (💰 button) or via the Settings (⚙️) in the Us tab.

### Store Links
In any recipe detail view, tap the 🏪 icon next to any ingredient to link it to one or more Dutch supermarkets and optionally specify the aisle.

### Household Members
Currently hardcoded to: Emma, Luca, Mia, Tom (De Vries household). Edit the `MEMBERS` array in `src/index.html` to customize.

## Data Persistence

On device (Tauri), state is persisted to the app data directory via the `save_data` / `load_data` Rust commands. In a browser, `localStorage` is used as fallback.

Persisted data: user recipes, store links, favorites, ratings, dietary preferences, weekly budget.

## License

Private — De Vries household use only. 🏡
# dishswipe
