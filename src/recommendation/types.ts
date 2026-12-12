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

const OFFER_ID_RE = /^[a-z0-9-]+$/;
const REASON_SET: ReadonlySet<string> = new Set(REASON_CODES);

function assertOfferId(id: string): OfferId {
  if (!id || !OFFER_ID_RE.test(id)) {
    throw new Error(`invalid OfferId: ${JSON.stringify(id)}`);
  }
  return id as OfferId;
}

function assertNonEmpty(label: string, value: string): string {
  const trimmed = value.trim();
  if (!trimmed) {
    throw new Error(`${label} must be non-empty`);
  }
  return trimmed;
}

function assertNights(nights: number): number {
  if (!Number.isInteger(nights) || nights < 0 || nights > 6) {
    throw new Error(`nights out of range: ${nights}`);
  }
  return nights;
}

function assertYen(priceYen: number): Yen {
  if (!Number.isInteger(priceYen) || priceYen < 1 || priceYen > 1_000_000) {
    throw new Error(`priceYen out of range: ${priceYen}`);
  }
  return priceYen as Yen;
}

function assertReason(reason: string): ReasonCode {
  if (!REASON_SET.has(reason)) {
    throw new Error(`unknown reason: ${reason}`);
  }
  return reason as ReasonCode;
}

function assertReviews(
  rating: number | null,
  reviewCount: number,
): Reviews {
  if (reviewCount === 0 && rating === null) {
    return { kind: "none" };
  }
  if (
    reviewCount >= 1 &&
    rating !== null &&
    Number.isFinite(rating) &&
    rating >= 0 &&
    rating <= 5 &&
    Number.isInteger(rating * 10)
  ) {
    return {
      kind: "scored",
      rating: rating as Rating,
      count: reviewCount,
    };
  }
  throw new Error(
    `invalid reviews: rating=${String(rating)} count=${reviewCount}`,
  );
}

export function travelOffer(input: TravelOfferInput): TravelOffer {
  return {
    id: assertOfferId(input.id),
    title: assertNonEmpty("title", input.title),
    summary: assertNonEmpty("summary", input.summary),
    area: assertNonEmpty("area", input.area),
    nights: assertNights(input.nights),
    reason: assertReason(input.reason),
    priceYen: assertYen(input.priceYen),
    reviews: assertReviews(input.rating, input.reviewCount),
  };
}
