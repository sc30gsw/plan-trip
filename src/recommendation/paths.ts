import type { OfferId } from "./types";

export function offerPath(id: OfferId): string {
  return `/offers/${id}`;
}

export function offerImageSrc(id: OfferId): string {
  return `/offers/${id}.jpg`;
}

export function catalogPath(): string {
  return "/offers";
}
