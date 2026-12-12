import { travelOffer, type TravelOffer, type TravelOfferInput } from "./types";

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

function assertUniqueOfferIds(list: readonly TravelOffer[]): void {
  const seen = new Set<string>();
  for (const offer of list) {
    if (seen.has(offer.id)) {
      throw new Error(`duplicate OfferId: ${offer.id}`);
    }
    seen.add(offer.id);
  }
}

const built = offerInputs.map(travelOffer);
assertUniqueOfferIds(built);

export const offers: readonly TravelOffer[] = built;
