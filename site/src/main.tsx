import { hydrateRoot } from "react-dom/client";
import "./styles.css";
import { App } from "./App";
import { copy, } from "./content";
import { rootFor } from "./root";
import type { Lang } from "./shots";

const lang: Lang = document.documentElement.lang.startsWith("fr") ? "fr" : "en";
hydrateRoot(document.getElementById("root")!, <App copy={copy[lang]} root={rootFor(lang)} />);
