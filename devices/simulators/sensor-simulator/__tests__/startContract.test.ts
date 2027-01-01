import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import express from "express";
import { readFileSync } from "node:fs";
import request from "supertest";

import { mySimulationBuildings, parseStart } from "../src/models/signal.js";
import router from "../src/router.js";
import { Simulator } from "../src/services/simulatorService.js";

// Telemetry builds the start body in Rust and this simulator parses it by hand;
// `schemas/fixtures/simulation-start.json` is the only thing holding the two to one shape.
type Body = Record<string, unknown>;
const fixture = JSON.parse(
  readFileSync("../../../schemas/fixtures/simulation-start.json", "utf8"),
) as {
  cases: { name: string; consumer: string; body: Body }[];
  rejected: { name: string; reason: string; body: Body }[];
};

const bodyFor = (consumer: string): Body => {
  const found = fixture.cases.find((c) => c.consumer === consumer);
  if (!found) throw new Error(`the fixture has no ${consumer} case`);
  return found.body;
};

const sensor = (sensorType: string) => ({
  sensorId: `id-${sensorType}`,
  sensorType,
  roomId: "room-lab-2",
});

// readingsFor is private: reaching it through a cast is cheaper than exporting it for a test.
const internals = (simulator: Simulator) =>
  simulator as unknown as {
    readingsFor(sensors: unknown): Record<string, unknown>[];
  };

const app = express().use(express.json()).use(router);

beforeEach(() => {
  mySimulationBuildings.activeBuildings = [];
});

describe("the start body telemetry sends", () => {
  const sentHere = fixture.cases.filter((c) =>
    ["sensor-simulator", "any"].includes(c.consumer),
  );

  it.each(sentHere.map((c) => [c.name, c.body] as const))(
    "parses %s",
    (_name, body) => {
      expect(parseStart(body)).toEqual(body);
    },
  );

  it.each(fixture.rejected.map((c) => [c.name, c.body] as const))(
    "refuses %s",
    (_name, body) => {
      expect(() => parseStart(body)).toThrow();
    },
  );
});

describe("readings follow the sensors, not the rooms", () => {
  it("produces one reading per sensor, of its kind, in its room", () => {
    const readings = internals(new Simulator()).readingsFor(
      bodyFor("sensor-simulator")["sensors"],
    );

    expect(readings.map((r) => [r["type"], r["roomId"]])).toEqual([
      ["temperature", "room-lab-2"],
      ["people_count", "room-lab-2"],
    ]);
  });

  it("produces nothing for a kind it does not simulate", () => {
    const readings = internals(new Simulator()).readingsFor([
      sensor("air_quality"),
      sensor("router"),
    ]);

    expect(readings).toEqual([]);
  });
});

describe("start and stop", () => {
  it("drops the building when told to simulate no sensors", () => {
    const simulator = new Simulator();
    mySimulationBuildings.push({
      buildingId: "bldg-3f2b4c5d",
      sensors: [sensor("temperature")],
    });

    simulator.startOrAdd(parseStart(bodyFor("any")));

    expect(mySimulationBuildings.activeBuildings).toEqual([]);
    expect(simulator.getIsRunning("bldg-3f2b4c5d")).toBe(false);
  });

  it("stopping a building it never simulated is not an error", () => {
    expect(() => new Simulator().stop("ghost")).not.toThrow();
  });

  it.each([
    ["between two sends", 0],
    ["while a send is in flight", 5_000],
  ])("sends one batch per tick after a restart %s", async (_name, answerMs) => {
    jest.useFakeTimers();
    const send = jest
      .spyOn(globalThis, "fetch")
      .mockImplementation(
        () =>
          new Promise((resolve) =>
            setTimeout(() => resolve(new Response()), answerMs),
          ),
      );
    try {
      const simulator = new Simulator();
      const building = {
        buildingId: "bldg-3f2b4c5d",
        sensors: [sensor("temperature")],
      };
      simulator.startOrAdd(building);
      await jest.advanceTimersByTimeAsync(1_000);
      simulator.stop(building.buildingId);
      simulator.startOrAdd(building);

      send.mockClear();
      await jest.advanceTimersByTimeAsync(35_000);
      expect(send).toHaveBeenCalledTimes(3);

      simulator.stop(building.buildingId);
      await jest.advanceTimersByTimeAsync(35_000);
      expect(send).toHaveBeenCalledTimes(3);
    } finally {
      send.mockRestore();
      jest.useRealTimers();
    }
  });
});

describe("POST /control/start", () => {
  it("refuses the old body that chose its own ingest target", async () => {
    const response = await request(app)
      .post("/control/start")
      .send({
        buildingId: "bldg-3f2b4c5d",
        roomIds: ["room-lab-2"],
        targetUrl: "http://localhost/telemetry/",
      });

    expect(response.status).toBe(400);
  });

  it("accepts the body telemetry sends", async () => {
    const response = await request(app)
      .post("/control/start")
      .send(bodyFor("any"));

    expect(response.status).toBe(200);
  });
});

describe("device commands", () => {
  it.each(["/control/receive", "/control/increase", "/control/decrease"])(
    "POST %s answers 202",
    async (path) => {
      const response = await request(app).post(path).send({ value: 21 });

      expect(response.status).toBe(202);
    },
  );
});
