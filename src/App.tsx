import { RecommendationSection } from "./recommendation/RecommendationSection";
import { offers } from "./recommendation/offers";
import { catalogPath } from "./recommendation/paths";
import "./App.css";

export default function App() {
  return (
    <div class="site">
      <header class="site-chrome">
        <a class="site-logo" href="/">
          Shoply
        </a>
        <nav class="site-nav" aria-label="メイン">
          <a href="/domestic">国内旅行</a>
          <a href="/abroad">海外旅行</a>
          <a href="/hotels">ホテル</a>
        </nav>
        <form class="site-search" role="search" onSubmit={(e) => e.preventDefault()}>
          <label class="site-search-label" for="site-q">
            行き先を検索
          </label>
          <input
            id="site-q"
            type="search"
            name="q"
            placeholder="行き先・キーワード"
            autocomplete="off"
          />
        </form>
      </header>

      <main class="site-main">
        <RecommendationSection offers={offers} seeAllHref={catalogPath()} />
      </main>
    </div>
  );
}
