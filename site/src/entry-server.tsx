import { renderToString } from "react-dom/server";
import { App } from "./App";
import { copy } from "./content";
import { rootFor } from "./root";
import type { Lang } from "./shots";

export function render(lang: Lang): string {
  return renderToString(<App copy={copy[lang]} root={rootFor(lang)} />);
}
export { copy };
