import test from 'node:test';
import assert from 'node:assert/strict';
import {
    parseMeasurement,
    evalToInches,
    formatMeasurement,
    hasExplicitDivision,
    ConstructionEngine,
} from '../js/engines/construction.js';
import { state } from '../js/state.js';

function approx(actual, expected, eps = 1e-6) {
    assert.ok(
        Math.abs(actual - expected) <= eps,
        `Expected ${actual} to be within ${eps} of ${expected}`
    );
}

test('parseMeasurement: fractions are parsed accurately (not truncated to numerator)', () => {
    approx(parseMeasurement('1/2"'), 0.5);
    approx(parseMeasurement('3/4"'), 0.75);
    approx(parseMeasurement('5/16"'), 5 / 16);
    approx(parseMeasurement('6 5/16"'), 6.3125);
    approx(parseMeasurement("10' 3/8\""), 120.375);
    approx(parseMeasurement("10' 6 3/4\""), 126.75);
    approx(parseMeasurement("10'"), 120);
    approx(parseMeasurement('12"'), 12);
    approx(parseMeasurement('2yrd'), 72);
    approx(parseMeasurement('1.5 yd'), 54);
});

test('parseMeasurement: metric single and compound units', () => {
    approx(parseMeasurement('25.4mm'), 1);
    approx(parseMeasurement('2.54cm'), 1);
    approx(parseMeasurement('1m'), 1000 / 25.4);
    approx(parseMeasurement('2m 500mm'), 2500 / 25.4);
    approx(parseMeasurement('1m 25cm 4mm'), 1254 / 25.4);
});

test('evalToInches: arithmetic with feet, inches, fractions, and ÷', () => {
    approx(evalToInches("5' 6\" + 2' 9\""), 99);
    approx(evalToInches('1/2" + 3/4"'), 1.25);
    approx(evalToInches('6 5/16" + 1 1/8"'), 7.4375);
    approx(evalToInches("10' 3/8\" - 1/2\""), 119.875);
    approx(evalToInches("20' ÷ 16\""), 15);
    approx(evalToInches("20' / 16\""), 15);
    approx(evalToInches("12' * 12'"), 144 * 144);
    approx(evalToInches("(10' + 2') / 4"), 36);
    approx(evalToInches("100' + 10%"), 1320);
    approx(evalToInches("100' - 10%"), 1080);
    approx(evalToInches("100' * 15%"), 180);
    assert.throws(() => evalToInches("10' / 0"));
    assert.throws(() => evalToInches("10' +"));
    assert.throws(() => evalToInches("(10' + 2'"));
});

test('formatMeasurement: imperial 1/32" rounding, carry, and negatives', () => {
    assert.equal(formatMeasurement(0, false), '0"');
    assert.equal(formatMeasurement(120, false), "10'");
    assert.equal(formatMeasurement(99, false), "8' 3\"");
    assert.equal(formatMeasurement(126.75, false), "10' 6 3/4\"");
    assert.equal(formatMeasurement(0.5, false), '1/2"');
    assert.equal(formatMeasurement(11.999, false), "1'");
    assert.equal(formatMeasurement(-33, false), "-2' 9\"");
    assert.equal(formatMeasurement(-0.25, false), '-1/4"');
});

test('formatMeasurement: metric exact mm/m formatting and negatives', () => {
    assert.equal(formatMeasurement(0, true), '0mm');
    assert.equal(formatMeasurement(1, true), '25mm');
    assert.equal(formatMeasurement(1000 / 25.4, true), '1m');
    assert.equal(formatMeasurement(2500 / 25.4, true), '2m 500mm');
    assert.equal(formatMeasurement(-1500 / 25.4, true), '-1m 500mm');
});

test('hasExplicitDivision: distinguishes fraction slashes from division', () => {
    assert.equal(hasExplicitDivision("20'"), false);
    assert.equal(hasExplicitDivision("10' 3/8\""), false);
    assert.equal(hasExplicitDivision("20' ÷ 16\""), true);
    assert.equal(hasExplicitDivision("20' / 16\""), true);
    assert.equal(hasExplicitDivision('10/2'), true);
});

test('ConstructionEngine.append: smart fraction and spacing rules', () => {
    state.input = '0';
    ConstructionEngine.append(' 1/2"');
    assert.equal(state.input, '1/2"');

    state.input = '5"';
    ConstructionEngine.append(' 1/2"');
    assert.equal(state.input, '5 1/2"');

    state.input = "5'";
    ConstructionEngine.append('6');
    assert.equal(state.input, "5' 6");

    state.input = "5'";
    ConstructionEngine.append("'");
    assert.equal(state.input, "5'");

    state.input = '12.00 Sq Ft';
    ConstructionEngine.append('7');
    assert.equal(state.input, '7');

    state.input = '12.00 Sq Ft';
    ConstructionEngine.toggleSign();
    assert.equal(state.input, '12.00 Sq Ft');

    state.input = '10\'';
    ConstructionEngine.toggleSign();
    assert.equal(state.input, "-10'");
    ConstructionEngine.toggleSign();
    assert.equal(state.input, "10'");

    state.input = '16 pcs';
    ConstructionEngine.backspace();
    assert.equal(state.input, '0');
});

test('area, volume, and O.C. conversions match expected math', () => {
    approx(evalToInches("10' * 12'") / 144, 120);
    approx(evalToInches("1m * 1m") * 0.00064516, 1, 1e-4);
    approx(evalToInches("27' * 1' * 1'") / 46656, 1, 1e-6);
    approx(evalToInches("1m * 1m * 1m") * 0.000016387064, 1, 1e-4);
    // 20' wall at 16" O.C. -> 240 / 16 = 15 + 1 = 16 studs
    assert.equal(Math.ceil(evalToInches("20'") / 16) + 1, 16);
    assert.equal(Math.ceil(evalToInches("20' ÷ 16\"")) + 1, 16);
});
