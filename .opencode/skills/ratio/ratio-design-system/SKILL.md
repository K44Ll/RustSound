---
name: ratio-design-system
description: Use when building or reviewing UI for Ratio products - captures the Ratio visual language (ivory paper, ink, clay accent, four themes, serif/geist type pairing, editorial pt-BR tone) so new screens look like part of the ecosystem.
---

# Ratio Design System

## Brand

The mark is a compass/star with four points; the wordmark is `ratio` semibold. Tone of voice: editorial, restrained, pt-BR - "Software com direção.", "O norte é uma direção, não um lugar."

## Tokens

- `--paper: #f5f1e8` (ivory) - background
- `--ink: #141413` - text
- `--signal: #b05a3f` (clay/terracotta) - accent, used sparingly
- Themes: light, dark, black-green, white-green + follow-system. Every screen must work in each theme; use CSS variables, never hardcoded hex in components.
- Type: **Source Serif 4** for display/headlines, **Geist** for body, **Geist Mono** for micro-labels. Tailwind 4 utilities.

## Rules

- Quiet, high-contrast, lots of whitespace; borders and type carry hierarchy before color does.
- Accent color is for one focal element per view, not decoration.
- Micro-labels are mono, uppercase, small, letter-spaced.
- Copy is pt-BR, short, no exclamation marks, no marketing superlatives.
- Forms: visible labels, inline errors that preserve entered values, focus states from tokens.
- Public proposal/print pages in orcabase stay light-theme only by design.
- Talha has its own 4 app themes - keep its components consistent within that app while sharing the same visual DNA.

## Accessibility

Keyboard focus visible, AA contrast in all themes, semantic landmarks, alt text, reduced-motion respect. If a skill like `web-design-guidelines` is available, run it on new UI.
