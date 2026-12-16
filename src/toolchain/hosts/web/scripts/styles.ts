// Prints the shared renderer's stylesheet, Codicons included, for the page to carry.
import { codiconStyle } from "../../../vscode-extension/client/src/osprey-ui/icons";
import { VIEW_STYLES, WORKSPACE_STYLES } from "../../../vscode-extension/client/src/osprey-ui/styles";

// The shared renderer lays an unseen button over each accessible part of a canvas. The pointer must reach the canvas
// under it, and the keyboard's focus must be seen (Nimblesite/osprey#624).
const CANVAS_ACCESS = ".osp-access{pointer-events:none;color:transparent}.osp-access:focus-visible{opacity:1!important;outline:2px solid Highlight;outline-offset:2px;border-radius:8px}";

process.stdout.write(codiconStyle() + WORKSPACE_STYLES + VIEW_STYLES + CANVAS_ACCESS);
