import { startApplicationWorker } from "@sdui/web/worker";
import init, * as application from "./pkg/todo/todo";

startApplicationWorker({ application, initialize: init, surfaceId: "main" });
