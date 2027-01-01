import { Router } from "express";
import { start, stop, isRunning, isReceivingAction } from "./controller/simController.ts";
import { Simulator } from "./services/simulatorService.ts";

const router = Router();
const simulator = new Simulator();

router.post("/control/start", (req, res) => {
  start(simulator, req, res);
});

router.post("/control/stop", (req, res) => {
  stop(simulator, req, res);
});

router.get("/control/status", (req, res) => {
  isRunning(simulator, req, res);
});

router.post(["/control/receive", "/control/increase", "/control/decrease"], (req, res) => {
  isReceivingAction(req, res);
});

export default router;
