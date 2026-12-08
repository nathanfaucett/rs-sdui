import { startApplicationWorker } from "@sdui/web/worker";
import init, * as application from "./pkg/shell/shell.js";

startApplicationWorker({ application, initialize: init, surfaceId: "main" });
