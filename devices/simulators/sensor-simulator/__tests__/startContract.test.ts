import express from "express";
import assert from "node:assert/strict";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import type { AddressInfo } from "node:net";
import { after, before, beforeEach, describe, it } from "node:test";

import { mySimulationBuildings, parseStart } from "../src/models/signal.ts";
import router from "../src/router.ts";
import { Simulator } from "../src/services/simulatorService.ts";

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

const server = express().use(express.json()).use(router).listen(0);
before(() => once(server, "listening"));
after(() => server.close());

const post = (path: string, body: unknown) =>
  fetch(`http://127.0.0.1:${(server.address() as AddressInfo).port}${path}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });

beforeEach(() => {
  mySimulationBuildings.activeBuildings = [];
});

describe("the start body telemetry sends", () => {
  const sentHere = fixture.cases.filter((c) =>
    ["sensor-simulator", "any"].includes(c.consumer),
  );

  for (const { name, body } of sentHere) {
    it(`parses ${name}`, () => {
      assert.deepEqual(parseStart(body), body);
    });
  }

  for (const { name, body } of fixture.rejected) {
    it(`refuses ${name}`, () => {
      assert.throws(() => parseStart(body));
    });
  }
});

describe("readings follow the sensors, not the rooms", () => {
  it("produces one reading per sensor, of its kind, in its room", () => {
    const readings = internals(new Simulator()).readingsFor(
      bodyFor("sensor-simulator")["sensors"],
    );

    assert.deepEqual(
      readings.map((r) => [r["type"], r["roomId"]]),
      [
        ["temperature", "room-lab-2"],
        ["people_count", "room-lab-2"],
      ],
    );
  });

  it("produces nothing for a kind it does not simulate", () => {
    const readings = internals(new Simulator()).readingsFor([
      sensor("air_quality"),
      sensor("router"),
    ]);

    assert.deepEqual(readings, []);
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

    assert.deepEqual(mySimulationBuildings.activeBuildings, []);
    assert.equal(simulator.getIsRunning("bldg-3f2b4c5d"), false);
  });

  it("stopping a building it never simulated is not an error", () => {
    assert.doesNotThrow(() => new Simulator().stop("ghost"));
  });

  for (const [name, answerMs] of [
    ["between two sends", 0],
    ["while a send is in flight", 5_000],
  ] as const) {
    it(`sends one batch per tick after a restart ${name}`, async ({ mock }) => {
      mock.timers.enable({ apis: ["setInterval", "setTimeout"] });
      const send = mock.method(
        globalThis,
        "fetch",
        () =>
          new Promise<Response>((resolve) =>
            setTimeout(() => resolve(new Response()), answerMs),
          ),
      );
      // one second at a time, so the code awaiting an answer runs between two ticks
      const advance = async (seconds: number) => {
        for (let second = 0; second < seconds; second++) {
          mock.timers.tick(1_000);
          await new Promise(setImmediate);
        }
      };

      const simulator = new Simulator();
      const building = {
        buildingId: "bldg-3f2b4c5d",
        sensors: [sensor("temperature")],
      };
      simulator.startOrAdd(building);
      await advance(1);
      simulator.stop(building.buildingId);
      simulator.startOrAdd(building);

      send.mock.resetCalls();
      await advance(35);
      assert.equal(send.mock.callCount(), 3);

      simulator.stop(building.buildingId);
      await advance(35);
      assert.equal(send.mock.callCount(), 3);
    });
  }
});

describe("POST /control/start", () => {
  it("refuses the old body that chose its own ingest target", async () => {
    const response = await post("/control/start", {
      buildingId: "bldg-3f2b4c5d",
      roomIds: ["room-lab-2"],
      targetUrl: "http://localhost/telemetry/",
    });

    assert.equal(response.status, 400);
  });

  it("accepts the body telemetry sends", async () => {
    const response = await post("/control/start", bodyFor("any"));

    assert.equal(response.status, 200);
  });
});

describe("device commands", () => {
  for (const path of [
    "/control/receive",
    "/control/increase",
    "/control/decrease",
  ]) {
    it(`POST ${path} answers 202`, async () => {
      const response = await post(path, { value: 21 });

      assert.equal(response.status, 202);
    });
  }
});
