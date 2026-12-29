import express from "express";
import router from "./router.js";

const app = express();
const PORT = 3000;

app.use(express.json());
app.use("/", router);

// Health Check
app.get("/", (req, res) => {
  res.send({ status: "Service Running", simulator: "active" });
});

if (process.env.NODE_ENV !== "test") {
  app.listen(PORT);
}
