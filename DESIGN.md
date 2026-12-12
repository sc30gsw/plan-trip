# Synthesized design — travel recommend UI (Solid 2.0 + Vite)

## Synthesis decision

**Base: candidate-2** (UI-composition-first). Cross-judge 26/30 vs 19/30. Parent pick agrees.

Why: smaller public surface (`RecommendationSection` + `offers`), single `pageSize` signal owns columns/slice/dots, pin set lives on the section so hearts survive page changes, reviews as `none | scored`, no premature async `Loading` for static mock, full visual contract matching the Shoply mock.

## Grafts from candidate-1

1. **Duplicate OfferId check** at `offers.ts` init — throw if two inputs share an id (For keys + pin set depend on uniqueness).
2. **`matchMedia` for pageSize** — subscribe to breakpoint queries instead of every `resize`; write into the same single `pageSize` signal; cleanup via `onSettled` return.
3. **Skip** per-offer `reason.detail` for v1 — assign distinct `ReasonCode`s so labels differ; YAGNI until copy needs freeform sentences.

## Rejected from candidate-1

- Three-layer `domain/state/ui` + branded parse pipeline for static mock.
- Async `createMemo` + `<Loading>` when data is sync.
- Separate `createFavorites` / `createCarousel` modules (logic stays inside the section).
- Dual breakpoint sources (JS + CSS grid overrides).

## Data shape (organizing structure)

- **Typed model:** `TravelOffer` with branded `OfferId` / `Yen` / `Rating`, closed `ReasonCode` from `REASON_CODES as const`, `Reviews` as discriminated union `none | scored`.
- **Boundary:** `travelOffer(input)` smart constructor; mock via `as const satisfies TravelOfferInput[]` then `map(travelOffer)` + duplicate-id assert.
- **State machine (local):** section owns `{ pageSize, pageIndex, pinned }` with single writers `setPageSize` (media only), `goTo`, `togglePin`; `safeIndex` / `visible` / `pageCount` derived via `createMemo`.
- **UI:** `RecommendationSection` (stateful) → non-exported `TravelCard` (props-in).

## Module map (as built)

```
src/
  index.tsx
  app.tsx
  recommendation/
    types.ts
    offers.ts
    paths.ts
    RecommendationSection.tsx   # includes non-exported TravelCard
    recommendation.css
public/offers/*.jpg             # id-matched placeholders OK
```

## Solid 2.0 notes for implementer

- Use `onSettled` (not `onMount`) for media subscription + cleanup return.
- Do not destructure props.
- Do not clone offer objects in `visible` (slice only) — For keys by reference.
- Confirm installed Solid's `For` child callback shape (value vs accessor) against node_modules docs before writing JSX; write to match the installed version.
- No createResource / batch / startTransition / on / produce / createComputed / createMutable / createEffect / onMount.

## Visual contract (from c2)

Accent `#2563EB`, page bg `#F6F7FB`, card white radius 16px, badge `#EFF6FF`, heart on `#E11D48`, dots 8px / current 24px with ≥44px hit, photo 16:10 cover, Japanese copy defaults as in c2 USAGE.
