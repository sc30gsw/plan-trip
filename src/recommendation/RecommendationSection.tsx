import {
  For,
  Show,
  createMemo,
  createSignal,
  onSettled,
  type JSX,
} from "solid-js";
import { catalogPath, offerImageSrc, offerPath } from "./paths";
import type { OfferId, ReasonCode, TravelOffer } from "./types";
import "./recommendation.css";

const REASON_LABEL = {
  season: "今の季節に向いている",
  shortStay: "日程を短く組める",
  value: "予算に対して手厚い",
  onsen: "湯が主目的",
  food: "食が主目的",
  scenery: "景色が主目的",
} as const satisfies Record<ReasonCode, string>;

const yenFormat = new Intl.NumberFormat("ja-JP", {
  style: "currency",
  currency: "JPY",
  maximumFractionDigits: 0,
});

type PageSize = 1 | 2 | 4;

function pageSizeForWidth(width: number): PageSize {
  if (width >= 1100) return 4;
  if (width >= 720) return 2;
  return 1;
}

function pageSizeFromMatchMedia(): PageSize {
  if (window.matchMedia("(min-width: 1100px)").matches) return 4;
  if (window.matchMedia("(min-width: 720px)").matches) return 2;
  return 1;
}

let headingSeq = 0;

export function RecommendationSection(props: {
  offers: readonly TravelOffer[];
  title?: string;
  subtitle?: string;
  seeAllHref?: string;
}): JSX.Element {
  const headingId = `rec-heading-${++headingSeq}`;

  const [pageSize, setPageSize] = createSignal<PageSize>(
    pageSizeForWidth(window.innerWidth),
  );
  const [pageIndex, setPageIndex] = createSignal(0);
  const [pinned, setPinned] = createSignal<ReadonlySet<OfferId>>(new Set());

  onSettled(() => {
    const wide = window.matchMedia("(min-width: 1100px)");
    const mid = window.matchMedia("(min-width: 720px)");
    const sync = () => {
      const next = pageSizeFromMatchMedia();
      if (next !== pageSize()) setPageSize(next);
    };
    sync();
    wide.addEventListener("change", sync);
    mid.addEventListener("change", sync);
    return () => {
      wide.removeEventListener("change", sync);
      mid.removeEventListener("change", sync);
    };
  });

  const pageCount = createMemo(() => {
    const count = props.offers.length;
    if (count === 0) return 0;
    return Math.ceil(count / pageSize());
  });

  const safeIndex = createMemo(() => {
    const count = pageCount();
    if (count === 0) return 0;
    return Math.min(pageIndex(), count - 1);
  });

  const visible = createMemo(() => {
    const size = pageSize();
    const start = safeIndex() * size;
    return props.offers.slice(start, start + size);
  });

  const dotIndexes = createMemo(() =>
    Array.from({ length: pageCount() }, (_, index) => index),
  );

  function goTo(next: number): void {
    const count = pageCount();
    if (count === 0) {
      setPageIndex(0);
      return;
    }
    const clamped = Math.max(0, Math.min(next, count - 1));
    setPageIndex(clamped);
  }

  function togglePin(id: OfferId): void {
    const next = new Set(pinned());
    if (next.has(id)) next.delete(id);
    else next.add(id);
    setPinned(next);
  }

  function onDotsKeyDown(event: KeyboardEvent): void {
    switch (event.key) {
      case "ArrowLeft":
        event.preventDefault();
        goTo(safeIndex() - 1);
        break;
      case "ArrowRight":
        event.preventDefault();
        goTo(safeIndex() + 1);
        break;
      case "Home":
        event.preventDefault();
        goTo(0);
        break;
      case "End":
        event.preventDefault();
        goTo(pageCount() - 1);
        break;
      default:
        break;
    }
  }

  return (
    <section class="rec" aria-roledescription="カルーセル" aria-labelledby={headingId}>
      <header class="rec-head">
        <div>
          <h2 id={headingId}>{props.title ?? "あなたへのおすすめ"}</h2>
          <p>{props.subtitle ?? "気軽に比べられる候補"}</p>
        </div>
        <a class="rec-see-all" href={props.seeAllHref ?? catalogPath()}>
          すべて見る
        </a>
      </header>

      <div
        class="rec-row"
        style={{
          "grid-template-columns": `repeat(${pageSize()}, minmax(0, 1fr))`,
        }}
      >
        <For each={visible()} fallback={<p class="rec-empty">該当する旅がありません</p>}>
          {(offer) => (
            <TravelCard
              offer={offer}
              favorited={pinned().has(offer.id)}
              onToggleFavorite={togglePin}
            />
          )}
        </For>
      </div>

      <p class="rec-live" aria-live="polite">
        {pageCount() === 0 ? "" : `${safeIndex() + 1} / ${pageCount()} ページ`}
      </p>

      <Show when={pageCount() > 1}>
        <div
          class="rec-dots"
          role="tablist"
          aria-label="ページ"
          onKeyDown={onDotsKeyDown}
        >
          <For each={dotIndexes()}>
            {(page) => (
              <button
                type="button"
                class="rec-dot"
                role="tab"
                aria-selected={page === safeIndex() ? "true" : "false"}
                aria-label={`${page + 1}ページ目`}
                onClick={() => goTo(page)}
              />
            )}
          </For>
        </div>
      </Show>
    </section>
  );
}

function ReviewsBlock(props: { reviews: TravelOffer["reviews"] }): JSX.Element {
  const reviews = props.reviews;
  if (reviews.kind === "none") {
    return <span>評価はまだありません</span>;
  }
  const rating = reviews.rating;
  return (
    <>
      <span class="travel-card-stars" aria-hidden="true">
        {[0, 1, 2, 3, 4].map((starIndex) => {
          const fill = Math.min(1, Math.max(0, rating - starIndex));
          return (
            <span class="travel-card-star">
              <svg viewBox="0 0 24 24" width="14" height="14">
                <path
                  d="M12 3.2l2.4 4.9 5.4.8-3.9 3.8.9 5.4L12 15.6 7.2 18.1l.9-5.4L4.2 8.9l5.4-.8L12 3.2z"
                  fill="#E5E7EB"
                />
              </svg>
              <span
                class="travel-card-star-fill"
                style={{ width: `${fill * 100}%` }}
              >
                <svg viewBox="0 0 24 24" width="14" height="14">
                  <path
                    d="M12 3.2l2.4 4.9 5.4.8-3.9 3.8.9 5.4L12 15.6 7.2 18.1l.9-5.4L4.2 8.9l5.4-.8L12 3.2z"
                    fill="#F59E0B"
                  />
                </svg>
              </span>
            </span>
          );
        })}
      </span>
      <span>
        {rating}（{reviews.count}件）
      </span>
    </>
  );
}

function TravelCard(props: {
  offer: TravelOffer;
  favorited: boolean;
  onToggleFavorite: (id: OfferId) => void;
}): JSX.Element {
  const stayLabel =
    props.offer.nights === 0 ? "日帰り" : `${props.offer.nights}泊`;
  const heartNoteId = `fav-note-${props.offer.id}`;

  return (
    <article class="travel-card">
      <div class="travel-card-media">
        <img src={offerImageSrc(props.offer.id)} alt="" />
        <button
          type="button"
          class={["travel-card-heart", { "is-on": props.favorited }]}
          aria-pressed={props.favorited ? "true" : "false"}
          aria-label={
            props.favorited ? "お気に入りから外す" : "お気に入りに残す"
          }
          aria-describedby={heartNoteId}
          onClick={() => props.onToggleFavorite(props.offer.id)}
        >
          <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true">
            <path
              d="M12 21s-6.7-4.35-9.33-7.4C.8 11.4.5 8.2 2.4 6.2A4.5 4.5 0 0 1 12 6.7a4.5 4.5 0 0 1 9.6-.5c1.9 2 1.6 5.2-.27 7.4C18.7 16.65 12 21 12 21z"
              fill={props.favorited ? "currentColor" : "none"}
              stroke="currentColor"
              stroke-width="1.8"
            />
          </svg>
        </button>
        <span id={heartNoteId} class="travel-card-sr">
          このページを表示しているあいだだけ残ります
        </span>
      </div>

      <div class="travel-card-body">
        <p class="travel-card-meta">
          {props.offer.area}
          <span aria-hidden="true"> · </span>
          {stayLabel}
        </p>
        <h3 class="travel-card-title">
          <a href={offerPath(props.offer.id)}>{props.offer.title}</a>
        </h3>
        <p class="travel-card-summary">{props.offer.summary}</p>

        <div class="travel-card-reason">
          <span class="travel-card-reason-badge">おすすめ理由</span>
          <span>{REASON_LABEL[props.offer.reason]}</span>
        </div>

        <p class="travel-card-price">
          {yenFormat.format(props.offer.priceYen)}
          <span class="travel-card-price-unit">/人・税込</span>
        </p>

        <div class="travel-card-reviews">
          <ReviewsBlock reviews={props.offer.reviews} />
        </div>
      </div>
    </article>
  );
}
