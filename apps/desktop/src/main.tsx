import { render } from "solid-js/web";
import { connect } from "./api";
import "@fontsource-variable/geist";
import "./styles/tokens.css";
import "./styles/app.css";

const root = document.getElementById("root")!;
const route = location.hash.replace("#", "");

connect();

(async () => {
  if (route === "overlay") {
    const { default: Overlay } = await import("./overlay/Overlay");
    render(() => <Overlay />, root);
  } else if (route === "little") {
    const { default: Little } = await import("./little/Little");
    render(() => <Little />, root);
  } else {
    const { default: App } = await import("./App");
    render(() => <App />, root);
  }
})();
