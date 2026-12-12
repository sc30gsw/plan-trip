# Sketch

UI を先に組む。ドメインサービスもストアも置かない。呼び出し側が触る型は `TravelOffer` とセクションの props だけ。

Solid 2.0 で使うもの: `createSignal`、`createMemo`、`For`、`Show`、`onSettled`。`Loading` と `isPending` は非同期が無いので使わない。`createResource`、`createEffect`、`batch`、`startTransition`、`on`、`produce`、`createComputed`、`createMutable`、`onMount` は使わない。`onMount` は 2.0 に無い。幅の購読は `onSettled` が返す cleanup に置く。

props は分割代入しない。JSX と memo の中で `props.offers` のように読む。`For` の `each` にはアクセサではなく `visible()` の配列を渡す。`class` を使う。

## モジュール

```
src/
  index.tsx                              マウントだけ
  app.tsx                                セクションを一つ置く
  recommendation/
    types.ts                             境界の型と travelOffer
    offers.ts                            readonly 配列。このファイルだけが travelOffer を量産する
    paths.ts                             パス文字列の唯一の表
    RecommendationSection.tsx            ページ index、ページサイズ、ピン集合、ドット
    TravelCard.tsx                       1枚の表示とハート操作。外へは export しない
    recommendation.css                   見た目。コンポーネントが二つのファイルに分かれていてもこの1枚
```

依存の向き:

```
app → RecommendationSection → TravelCard
                ↓                  ↓
             offers → types      types
             paths               paths
             recommendation.css  recommendation.css
```

`offers.ts` はコンポーネントを import しない。`TravelCard.tsx` は `offers.ts` を import しない。循環は作らない。`index.ts` のバレルは置かない。理由文の表を外から import する口を作らない。

## 型

理由コードの源は配列一つ。型はその要素から引く。表示文はカード内の `Record<ReasonCode, string>` で、`satisfies` が欠落をコンパイルエラーにする。コードを足す手順は、配列に足してからカードの表を埋める。第三の一覧は作らない。

理由は候補そのものについての編集上の一言。利用者の履歴や出発地から計算しない。泊数・価格からの派生関数も作らない。

```ts
const REASON_CODES = [
  "season",
  "shortStay",
  "value",
  "onsen",
  "food",
  "scenery",
] as const;

export type ReasonCode = (typeof REASON_CODES)[number];

declare const offerIdBrand: unique symbol;
export type OfferId = string & { readonly [offerIdBrand]: "OfferId" };

declare const yenBrand: unique symbol;
export type Yen = number & { readonly [yenBrand]: "Yen" };

declare const ratingBrand: unique symbol;
export type Rating = number & { readonly [ratingBrand]: "Rating" };

export type Reviews =
  | { readonly kind: "none" }
  | { readonly kind: "scored"; readonly rating: Rating; readonly count: number };

export type TravelOffer = {
  readonly id: OfferId;
  readonly title: string;
  readonly summary: string;
  readonly area: string;
  readonly nights: number;
  readonly reason: ReasonCode;
  readonly priceYen: Yen;
  readonly reviews: Reviews;
};

export type TravelOfferInput = {
  readonly id: string;
  readonly title: string;
  readonly summary: string;
  readonly area: string;
  readonly nights: number;
  readonly reason: ReasonCode;
  readonly priceYen: number;
  readonly rating: number | null;
  readonly reviewCount: number;
};
```

`rating` と `reviewCount` を出力型の並列フィールドにしない。0件なのに星がある、星があるのに0件、を型で同時に書けなくする。

写真の URL はフィールドにしない。`paths.ts` の `offerImageSrc(id)` が `/offers/${id}.jpg` を返す。id とファイル名の対応はそこだけ。

## 境界

```ts
export function travelOffer(input: TravelOfferInput): TravelOffer {
  // id: /^[a-z0-9-]+$/ に一致する非空。OfferId への assertion はこの関数の中だけ。
  // title, summary, area: trim 後に空なら throw。
  // nights: 整数 0..6。0 は日帰り。6 を超える長距離商品はこのカルーセルの外。
  //   天井: 7泊以上を載せる商品線が増えたら、この上限を上げる。
  // priceYen: 整数 1..1_000_000。0円と小数は throw。Yen への assertion は検査の後だけ。
  // reason: REASON_CODES に含まれること。型をすり抜けた文字列は throw。
  // reviews:
  //   reviewCount === 0 かつ rating === null → { kind: "none" }
  //   reviewCount >= 1 かつ rating が 0..5 の有限数で小数第1位まで → { kind: "scored", rating, count }
  //   それ以外は throw。Rating への assertion は scored の枝だけ。
  throw new Error("not implemented");
}
```

UI は `travelOffer` を呼ばない。不正なモックはモジュール初期化で落ち、描画関数の中では落ちない。

## データ

`offers.ts` はこの配列だけを export する。入力のリストは一つ。`map(travelOffer)` 以外の変換を挟まない。

```ts
const offerInputs = [
  {
    id: "kanazawa-onsen",
    title: "金沢の庭と湯",
    summary: "兼六園のあと、駅近くの湯に戻る2泊。",
    area: "石川",
    nights: 2,
    reason: "onsen",
    priceYen: 64800,
    rating: 4.6,
    reviewCount: 128,
  },
  {
    id: "naoshima-walk",
    title: "直島を歩いて帰る",
    summary: "島の作品を見て、その日のうちに戻る。",
    area: "香川",
    nights: 1,
    reason: "shortStay",
    priceYen: 42000,
    rating: 4.7,
    reviewCount: 86,
  },
  {
    id: "beppu-onsen",
    title: "別府で湯をはしご",
    summary: "地獄めぐりのあと、宿の湯で終わる。",
    area: "大分",
    nights: 2,
    reason: "onsen",
    priceYen: 39800,
    rating: 4.4,
    reviewCount: 210,
  },
  {
    id: "sapporo-snow",
    title: "札幌と小樽の雪",
    summary: "街歩きと運河を、冬の3泊にまとめる。",
    area: "北海道",
    nights: 3,
    reason: "season",
    priceYen: 89000,
    rating: 4.5,
    reviewCount: 164,
  },
  {
    id: "okinawa-coast",
    title: "沖縄本島の海",
    summary: "北谷と南城を、車でつなぐ3泊。",
    area: "沖縄",
    nights: 3,
    reason: "scenery",
    priceYen: 72000,
    rating: 4.3,
    reviewCount: 305,
  },
  {
    id: "ise-food",
    title: "伊勢志摩で食べる",
    summary: "朝市と海鮮を主目的にした2泊。",
    area: "三重",
    nights: 2,
    reason: "food",
    priceYen: 54000,
    rating: 4.7,
    reviewCount: 97,
  },
  {
    id: "fukuoka-yatai",
    title: "福岡を短く",
    summary: "屋台と太宰府を1泊で済ませる。",
    area: "福岡",
    nights: 1,
    reason: "value",
    priceYen: 28000,
    rating: 4.2,
    reviewCount: 412,
  },
  {
    id: "kamikochi-quiet",
    title: "松本から上高地",
    summary: "朝の静けさに合わせて2泊。",
    area: "長野",
    nights: 2,
    reason: "scenery",
    priceYen: 46000,
    rating: 4.6,
    reviewCount: 73,
  },
] as const satisfies readonly TravelOfferInput[];

export const offers: readonly TravelOffer[] = offerInputs.map(travelOffer);
```

8件。幅 1100px 以上のページサイズ 4 で 2 ページ。狭い幅ではページが増える。評価なしの行は v1 の配列に入れない。`kind: "none"` の表示はカード側にだけある。

## パス

```ts
export function offerPath(id: OfferId): string {
  // `/offers/${id}`。encode はしない。id の文字種は travelOffer が既に狭めている。
  throw new Error("not implemented");
}

export function offerImageSrc(id: OfferId): string {
  // `/offers/${id}.jpg`。public/offers/ のファイル名は id と一致させる。
  throw new Error("not implemented");
}

export function catalogPath(): string {
  // `/offers`
  throw new Error("not implemented");
}
```

このファイルが薄いのは意図どおり。仕事は「パスの形をコンポーネントの文字列結合から追い出す」ことだけ。

## セクション

```ts
export function RecommendationSection(props: {
  offers: readonly TravelOffer[];
  title?: string;
  subtitle?: string;
  seeAllHref?: string;
}): JSX.Element {
  throw new Error("not implemented");
}
```

props に `pageSize` は無い。列数を呼び出し側と CSS メディアクエリの両方で変えない。列数の源はセクション内の signal 一つ。

```ts
type PageSize = 1 | 2 | 4;

function pageSizeForWidth(width: number): PageSize {
  // 4件は カード最小約240px × 4 + 隙間24px × 3 + 左右余白。1100 はその合計の直前で切れないようにした下限。
  if (width >= 1100) return 4;
  if (width >= 720) return 2;
  return 1;
}
```

インスタンス初期化で一度だけ:

```ts
const [pageSize, setPageSize] = createSignal<PageSize>(
  pageSizeForWidth(window.innerWidth),
);
const [pageIndex, setPageIndex] = createSignal(0);
// この Set はこのセクションのインスタンスと生死を共にする。
// 同じ候補を同時に出す二つ目のセクション、またはページをまたぐ保存が要ったら、親へ持ち上げる。
const [pinned, setPinned] = createSignal<ReadonlySet<OfferId>>(new Set());

onSettled(() => {
  const onResize = () => {
    const next = pageSizeForWidth(window.innerWidth);
    if (next !== pageSize()) setPageSize(next);
  };
  window.addEventListener("resize", onResize);
  return () => window.removeEventListener("resize", onResize);
});

const pageCount = createMemo(() => {
  const count = props.offers.length;
  if (count === 0) return 0;
  return Math.ceil(count / pageSize());
});

// JSX が読む index はこれだけ。pageIndex がページ数を超えて残っていても、表示はここへ丸める。
// 幅が戻ったとき pageIndex を書き潰さないので、広い窓へ戻すと元のページに戻れる。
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
```

`setPageSize` の呼び出しは `onResize` だけ。`goTo` の呼び出しはドットの click と、ドット列のキーダウンだけ。ハートは `togglePin` だけ。`produce` は使わない。イベントハンドラの中で Set をコピーして置き換える。同じ Set を mutate して signal を起こさない。

見出し id はモジュール局所の連番で `rec-heading-${n}` を切る。props に id を足さない。セクションを二つにした場合の DOM id 衝突を、呼び出し側の手同期にしない。

JSX の骨格:

```tsx
<section class="rec" aria-roledescription="カルーセル" aria-labelledby={headingId}>
  <header class="rec-head">
    <div>
      <h2 id={headingId}>{props.title ?? "あなたへのおすすめ"}</h2>
      <p>{props.subtitle ?? "気軽に比べられる候補"}</p>
    </div>
    <a href={props.seeAllHref ?? catalogPath()}>すべて見る</a>
  </header>

  <div
    class="rec-row"
    style={{ "grid-template-columns": `repeat(${pageSize()}, minmax(0, 1fr))` }}
  >
    <For each={visible()} fallback={<p>該当する旅がありません</p>}>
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
    <div role="tablist" aria-label="ページ" onKeyDown={onDotsKeyDown}>
      <For each={dotIndexes()}>
        {(index) => (
          <button
            type="button"
            role="tab"
            aria-selected={index === safeIndex()}
            aria-label={`${index + 1}ページ目`}
            onClick={() => goTo(index)}
          />
        )}
      </For>
    </div>
  </Show>
</section>
```

ドット列のキー: `ArrowLeft` は `goTo(safeIndex() - 1)`、`ArrowRight` は `goTo(safeIndex() + 1)`、`Home` は `goTo(0)`、`End` は `goTo(pageCount() - 1)`。既定のスクロールは止める。矢印ボタンは置かない。モックの操作子はドットであり、移動関数は `goTo` 一つ。

`pageCount() === 0` のときドットは出さない。空の文言は `For` の `fallback`。見出しと「すべて見る」は残す。空専用のコンポーネントは作らない。

クライアント SPA なので `window` は初期化時にある。SSR 用の分岐は書かない。

## カード

ファイル外へは出さない。セクションと同じファイルに置くと、ページ計算と価格書式が一つの塊になる。ファイルは分ける。export はしない。

```ts
function TravelCard(props: {
  offer: TravelOffer;
  favorited: boolean;
  onToggleFavorite: (id: OfferId) => void;
}): JSX.Element {
  throw new Error("not implemented");
}
```

理由文。このオブジェクトが唯一の日本語化。

```ts
const REASON_LABEL = {
  season: "今の季節に向いている",
  shortStay: "日程を短く組める",
  value: "予算に対して手厚い",
  onsen: "湯が主目的",
  food: "食が主目的",
  scenery: "景色が主目的",
} as const satisfies Record<ReasonCode, string>;
```

`Switch` で同じ対応を書かない。

価格は `Intl.NumberFormat("ja-JP", { style: "currency", currency: "JPY", maximumFractionDigits: 0 })`。接尾は「/人・税込」。単位をデータに持たせない。v1 の価格はすべてこの単位。二種目の単位が現れたとき、はじめて判別子を `TravelOffer` に足す。

泊数の表示: `nights === 0` なら「日帰り」、それ以外は `${nights}泊`。地域と中点でつなぐ。

評価: `kind === "none"` なら「評価はまだありません」。`scored` なら星5つ（塗りは rating、端数は幅で示す）と「4.6（128件）」。星の SVG は `aria-hidden`。読み上げはテキスト側。星コンポーネントも評価コンポーネントも切らない。

ハート:

- `type="button"`
- `aria-pressed={props.favorited}`
- ラベルは押していないとき「お気に入りに残す」、押しているとき「お気に入りから外す」
- `aria-describedby` が指す視覚的に隠した文: 「このページを表示しているあいだだけ残ります」
- click は `props.onToggleFavorite(props.offer.id)` を一度呼ぶ

リンクはタイトルの `<a href={offerPath(props.offer.id)}>` が一つ。`a::after` をカード全面に伸ばす（`z-index: 0`）。ハートは `position: absolute; z-index: 1` でその上に置く。`::after` がボタンより上に来ると、ハートは見えていても押せない。写真を包む二つ目の `<a>` は置かない。ボタンを `<a>` の中に置かない。`img` の `alt` は空。リンク名はタイトル、地域と泊数は隣のテキストが読む。

写真の `src` は `offerImageSrc(props.offer.id)`。読み込み失敗時の差し替えロジックは書かない。親要素の背景 `#E5E7EB` が空きを埋める。

## 見た目の契約

`recommendation.css` に閉じる。ブレークポイントで `grid-template-columns` を上書きしない。列数はインラインスタイルの `repeat(pageSize, …)` だけが決める。

| トークン | 値 |
| --- | --- |
| ページ背景 | `#F6F7FB` |
| カード | `#FFFFFF`、角 16px、枠 `#E5E7EB` |
| 本文 | `#0F172A` |
| 補助文 | `#64748B` |
| アクセント | `#2563EB`（バッジ、価格、すべて見る、現在のドット、`:focus-visible`） |
| バッジ地 | `#EFF6FF` |
| ハートオフ | `#64748B` の線 |
| ハートオン | `#E11D48` の塗り |
| ドットオフ | `#CBD5E1` |
| 列の隙間 | 24px |
| カード内余白 | 16px |
| セクション左右 | 32px |

ドットの見た目は直径 8px、現在ページだけ幅 24px。ボタンの当たりは最低 44×44px。`rec-live` は `display: none` にしない。クリップで視覚から外す。ライブ領域を `display: none` にすると読み上げが死ぬ。

ヘッダは見出し群と「すべて見る」を両端に置く。カード写真は横長 16:10、`object-fit: cover`。
