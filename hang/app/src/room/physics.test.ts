import { afterEach, beforeEach, expect, test } from "bun:test";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as fc from "fast-check";
import { Bounds, Vector } from "./geometry";
import { Deform, repel, repelInto, STEP, Stepper } from "./physics";

let clock: Manual;
let installed: Clock.Installed;

beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
});

afterEach(() => installed.close());

const square = (x: number, y: number, size = 100) => new Bounds(Vector.create(x, y), Vector.create(size, size));

test("a zero vector normalizes to zero instead of NaN", () => {
	const zero = Vector.create(0, 0).normalize();
	expect(zero).toEqual(Vector.create(0, 0));
	expect(Vector.create(3, 4).normalize()).toEqual(Vector.create(0.6, 0.8));
});

test("the stepper runs one step per elapsed period at any frame rate", () => {
	const stepper = new Stepper();
	expect(stepper.advance()).toBe(0);

	// A 120Hz frame is half a step, so steps land on every other frame.
	const counts = [];
	for (let i = 0; i < 4; i++) {
		clock.jump(STEP.div(2));
		counts.push(stepper.advance());
	}
	expect(counts).toEqual([0, 1, 0, 1]);

	// A 30Hz frame runs two steps.
	clock.jump(STEP.mul(2));
	expect(stepper.advance()).toBe(2);
});

test("the stepper drops a backlog instead of catching up after a stall", () => {
	const stepper = new Stepper();
	stepper.advance();

	clock.jump(Clock.Duration.secs(10));
	expect(stepper.advance()).toBe(4);

	// Nothing carries over from the stall.
	clock.jump(STEP.div(2));
	expect(stepper.advance()).toBe(0);
});

test("overlapping tiles push apart along their centers, and separate tiles don't", () => {
	const force = repel(square(0, 0), square(50, 0));
	expect(force?.x).toBeLessThan(0);
	expect(force?.y).toBe(0);

	expect(repel(square(0, 0), square(100, 0))).toBeUndefined();
});

test("tiles with identical centers still push apart", () => {
	// A small tile centered on a larger one overlaps a fifth of their combined area, twice over.
	expect(repel(square(25, 25, 50), square(0, 0))).toEqual(Vector.create(0.4, 0));
});

test("wobble decays to exactly rest and leaves the subdivided mesh", () => {
	const deform = new Deform();
	deform.velocity = Vector.create(30, -40);
	deform.zoom = -2;
	expect(deform.active).toBe(true);

	let steps = 0;
	while (deform.velocity.length() > 0 || deform.zoom !== 0) {
		deform.step();
		steps++;
		expect(steps).toBeLessThan(100);
	}

	expect(deform.active).toBe(false);
	expect(deform.velocity).toEqual(Vector.create(0, 0));
	expect(deform.zoom).toBe(0);
});

test("Deform.step mutates velocity in place without allocating", () => {
	const deform = new Deform();
	const ref = deform.velocity;
	deform.velocity.x = 20;
	deform.velocity.y = -10;
	deform.zoom = 1.5;

	for (let i = 0; i < 60; i++) {
		deform.step();
		expect(deform.velocity).toBe(ref);
	}
	expect(deform.velocity).toEqual(Vector.create(0, 0));
	expect(deform.zoom).toBe(0);
});

test("repelInto matches the geometric Bounds.intersects reference across arbitrary bounds and scales", () => {
	// Independent reference implementation using Bounds.intersects() and Bounds.middle().
	const reference = (a: Bounds, b: Bounds): Vector | undefined => {
		const overlap = a.intersects(b);
		if (!overlap) return;
		const strength = (2 * overlap.area()) / (a.area() + b.area());
		let away = a.middle().sub(b.middle());
		if (away.x === 0 && away.y === 0) away = Vector.create(1, 0);
		return away.mult(strength);
	};
	const box = fc.record({
		x: fc.integer({ min: -500, max: 500 }),
		y: fc.integer({ min: -500, max: 500 }),
		w: fc.integer({ min: 1, max: 400 }),
		h: fc.integer({ min: 1, max: 400 }),
	});
	fc.assert(
		fc.property(box, box, fc.constantFrom(1, 10), (ra, rb, scale) => {
			const a = new Bounds(Vector.create(ra.x, ra.y), Vector.create(ra.w, ra.h));
			const b = new Bounds(Vector.create(rb.x, rb.y), Vector.create(rb.w, rb.h));
			const expected = reference(a, b);
			const outA = Vector.create(3, -5);
			const outB = Vector.create(-2, 7);
			const hit = repelInto(a, b, scale, outA, outB);
			if (!expected) {
				expect(hit).toBe(false);
				expect(outA).toEqual(Vector.create(3, -5));
				expect(outB).toEqual(Vector.create(-2, 7));
			} else {
				expect(hit).toBe(true);
				expect(outA.x).toBeCloseTo(3 + expected.x * scale, 10);
				expect(outA.y).toBeCloseTo(-5 + expected.y * scale, 10);
				expect(outB.x).toBeCloseTo(-2 - expected.x * scale, 10);
				expect(outB.y).toBeCloseTo(7 - expected.y * scale, 10);
			}
		}),
	);
});
