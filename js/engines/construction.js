import { state } from '../state.js';
import { UI } from '../ui.js';

export const MM_PER_INCH = 25.4;
export const SQ_IN_PER_SQ_FT = 144;
export const SQ_M_PER_SQ_IN = 0.00064516;
export const CU_IN_PER_CU_YD = 46656;
export const CU_M_PER_CU_IN = 0.000016387064;
export const DEFAULT_OC_SPACING_IN = 16;

const OUTPUT_SUFFIX_RE = /(Sq Ft|Sq M|Cu Yd|Cu M|pcs)$/;
const FRACTION_INSERT_RE = /^\s*(\d+\/\d+")$/;

// Order matters: match compound feet/inches/fractions and fractions before bare inches/numbers.
const MEASURE_PATTERN =
    /(\d+(?:\.\d+)?)'(?:\s*(\d+(?:\.\d+)?)\s+(\d+\/\d+)"?|\s*(\d+\/\d+)"?|\s*(\d+(?:\.\d+)?)(?!\/)"?)?|(\d+(?:\.\d+)?)\s+(\d+\/\d+)"|(\d+\/\d+)"|(\d+(?:\.\d+)?)"|(\d+(?:\.\d+)?)m(?![a-zA-Z])(?:\s*(\d+(?:\.\d+)?)cm)?(?:\s*(\d+(?:\.\d+)?)mm)?|(\d+(?:\.\d+)?)cm|(\d+(?:\.\d+)?)mm|(\d+(?:\.\d+)?)\s*(?:yrd|yd)\b/gi;

function parseFraction(frac) {
    const [nStr, dStr] = frac.split('/');
    const n = Number(nStr);
    const d = Number(dStr);
    if (!Number.isFinite(n) || !Number.isFinite(d) || d === 0) {
        throw new Error('Invalid fraction');
    }
    return n / d;
}

/**
 * Parse a single measurement string into inches.
 * Supports imperial (10' 6 3/4", 3/4", 5', 12", 2yrd) and metric (2m 500mm, 1.5m, 25cm, 500mm).
 */
export function parseMeasurement(raw) {
    const str = String(raw).toLowerCase().trim();
    if (!str) return 0;

    // Yards
    const yrdMatch = str.match(/^(-?\d+(?:\.\d+)?)\s*(?:yrd|yd)$/);
    if (yrdMatch) {
        return parseFloat(yrdMatch[1]) * 36;
    }

    // Metric (m, cm, mm — including compound like "2m 500mm" or "1m 25cm 5mm")
    if (/(?:mm|cm|m(?![a-z]))/.test(str)) {
        const sign = str.startsWith('-') ? -1 : 1;
        const body = str.replace(/^-/, '');
        let totalMM = 0;
        const mMatch = body.match(/(\d+(?:\.\d+)?)m(?![a-z])/);
        if (mMatch) totalMM += parseFloat(mMatch[1]) * 1000;
        const cmMatch = body.match(/(\d+(?:\.\d+)?)cm/);
        if (cmMatch) totalMM += parseFloat(cmMatch[1]) * 10;
        const mmMatch = body.match(/(\d+(?:\.\d+)?)mm/);
        if (mmMatch) totalMM += parseFloat(mmMatch[1]);
        return sign * (totalMM / MM_PER_INCH);
    }

    // Imperial (feet, whole inches, fractional inches — including negative)
    const sign = str.startsWith('-') ? -1 : 1;
    let body = str.replace(/^-/, '').trim();
    let totalInches = 0;

    const feetMatch = body.match(/^(\d+(?:\.\d+)?)'/);
    if (feetMatch) {
        totalInches += parseFloat(feetMatch[1]) * 12;
        body = body.slice(feetMatch[0].length).trim();
    }

    // Remove trailing inch quote
    body = body.replace(/"$/, '').trim();

    if (body) {
        // Match fraction first so "3/4" never gets parsed as whole integer "3"
        const mixedMatch = body.match(/^(\d+(?:\.\d+)?)\s+(\d+\/\d+)$/);
        const fracOnlyMatch = body.match(/^(\d+\/\d+)$/);
        const decOnlyMatch = body.match(/^(\d+(?:\.\d+)?)$/);

        if (mixedMatch) {
            totalInches += parseFloat(mixedMatch[1]) + parseFraction(mixedMatch[2]);
        } else if (fracOnlyMatch) {
            totalInches += parseFraction(fracOnlyMatch[1]);
        } else if (decOnlyMatch) {
            totalInches += parseFloat(decOnlyMatch[1]);
        } else {
            throw new Error(`Invalid measurement: ${raw}`);
        }
    }

    return sign * totalInches;
}

function tokenize(str) {
    // Normalize display symbols before scanning
    let src = String(str)
        .replace(/×/g, '*')
        .replace(/Math\.PI/g, 'π')
        .replace(/\bpi\b/gi, 'π');

    const tokens = [];
    let i = 0;

    while (i < src.length) {
        const ch = src[i];

        if (/\s/.test(ch)) {
            i++;
            continue;
        }

        // Try matching a measurement token at the current index
        MEASURE_PATTERN.lastIndex = i;
        const m = MEASURE_PATTERN.exec(src);
        if (m && m.index === i) {
            const inches = parseMeasurement(m[0]);
            tokens.push({ type: 'num', value: inches, isMeasure: true });
            i += m[0].length;
            continue;
        }

        if (ch === 'π') {
            tokens.push({ type: 'num', value: Math.PI, isMeasure: false });
            i++;
            continue;
        }

        // Bare number (decimal or integer)
        const numMatch = src.slice(i).match(/^(?:\d+(?:\.\d*)?|\.\d+)/);
        if (numMatch) {
            tokens.push({ type: 'num', value: parseFloat(numMatch[0]), isMeasure: false });
            i += numMatch[0].length;
            continue;
        }

        if (ch === '+' || ch === '-' || ch === '*' || ch === '/' || ch === '÷' || ch === '%') {
            tokens.push({ type: 'op', value: ch === '÷' ? '/' : ch });
            i++;
            continue;
        }

        if (ch === '(' || ch === ')') {
            tokens.push({ type: 'paren', value: ch });
            i++;
            continue;
        }

        throw new Error(`Unexpected token "${ch}" in expression`);
    }

    return tokens;
}

/**
 * Safely evaluate a construction expression to inches without using eval().
 * Supports +, -, *, / (and ×, ÷), parentheses, unary +/-, π/pi, and %.
 */
export function evalToInches(str) {
    const tokens = tokenize(str);
    if (tokens.length === 0) throw new Error('Empty expression');

    let pos = 0;
    const peek = () => tokens[pos];
    const consume = () => tokens[pos++];

    function parseExpr() {
        let left = parseTerm();

        while (peek()?.type === 'op' && (peek().value === '+' || peek().value === '-')) {
            const op = consume().value;
            let right = parseTerm();
            if (peek()?.type === 'op' && peek().value === '%') {
                consume();
                right = left * (right / 100);
            }
            left = op === '+' ? left + right : left - right;
        }

        return left;
    }

    function parseTerm() {
        let left = parseUnary();

        while (peek()?.type === 'op' && (peek().value === '*' || peek().value === '/')) {
            const op = consume().value;
            let right = parseUnary();
            if (peek()?.type === 'op' && peek().value === '%') {
                consume();
                right = right / 100;
            }
            if (op === '/') {
                if (right === 0) throw new Error('Division by zero');
                left = left / right;
            } else {
                left = left * right;
            }
        }

        return left;
    }

    function parseUnary() {
        if (peek()?.type === 'op' && (peek().value === '+' || peek().value === '-')) {
            const op = consume().value;
            const val = parseUnary();
            return op === '-' ? -val : val;
        }
        return parsePrimary();
    }

    function parsePrimary() {
        const tok = peek();
        if (!tok) throw new Error('Unexpected end of expression');

        let val;
        if (tok.type === 'num') {
            consume();
            val = tok.value;
        } else if (tok.type === 'paren' && tok.value === '(') {
            consume();
            val = parseExpr();
            const close = consume();
            if (!close || close.type !== 'paren' || close.value !== ')') {
                throw new Error('Mismatched parentheses');
            }
        } else {
            throw new Error(`Unexpected token: ${tok.value}`);
        }

        // Handle standalone trailing % (only when not consumed by binary + / - / * / /)
        return val;
    }

    let result = parseExpr();
    if (peek()?.type === 'op' && peek().value === '%' && tokens.length === 2) {
        consume();
        result = result / 100;
    }
    if (pos < tokens.length) {
        throw new Error(`Unexpected trailing token: ${tokens[pos].value}`);
    }
    if (!Number.isFinite(result)) {
        throw new Error('Result is not finite');
    }

    return result;
}

export function hasExplicitDivision(str) {
    try {
        return tokenize(str).some((t) => t.type === 'op' && t.value === '/');
    } catch {
        return false;
    }
}

function gcd(a, b) {
    return b ? gcd(b, a % b) : a;
}

/**
 * Format a value in inches as imperial (rounded to nearest 1/32") or metric (nearest mm).
 */
export function formatMeasurement(val, isMetric = false) {
    if (typeof val !== 'number' || !Number.isFinite(val)) return 'Error';

    if (isMetric) {
        const totalMM = Math.round(Math.abs(val) * MM_PER_INCH);
        if (totalMM === 0) return '0mm';
        const sign = val < 0 ? '-' : '';
        const meters = Math.floor(totalMM / 1000);
        const mm = totalMM % 1000;
        const parts = [];
        if (meters > 0) parts.push(`${meters}m`);
        if (mm > 0) parts.push(`${mm}mm`);
        return sign + parts.join(' ');
    }

    const total32 = Math.round(Math.abs(val) * 32);
    if (total32 === 0) return '0"';

    const sign = val < 0 ? '-' : '';
    const totalInches = Math.floor(total32 / 32);
    const rem32 = total32 % 32;
    const feet = Math.floor(totalInches / 12);
    const wholeInches = totalInches % 12;

    let fracStr = '';
    if (rem32 > 0) {
        const common = gcd(rem32, 32);
        fracStr = `${rem32 / common}/${32 / common}`;
    }

    const parts = [];
    if (feet > 0) parts.push(`${feet}'`);

    if (wholeInches > 0 && fracStr) {
        parts.push(`${wholeInches} ${fracStr}"`);
    } else if (wholeInches > 0) {
        parts.push(`${wholeInches}"`);
    } else if (fracStr) {
        parts.push(`${fracStr}"`);
    }

    return sign + parts.join(' ');
}

function detectMetricInput(str) {
    const hasMetric = /\d\s*(?:mm|cm|m(?![a-z]))/i.test(str);
    const hasImperial = /['"]|\b(?:yrd|yd)\b/i.test(str);
    if (hasMetric && !hasImperial) return true;
    if (hasImperial && !hasMetric) return false;
    return state.constUnit === 'metric';
}

export const ConstructionEngine = {
    parse: parseMeasurement,
    evalToInches,
    format: formatMeasurement,

    setUnit: (unit) => {
        if (unit !== 'imperial' && unit !== 'metric') return;
        state.constUnit = unit;
    },

    append: (val) => {
        const isResult = OUTPUT_SUFFIX_RE.test(state.input);
        const isOperator = /^[+\-*÷/]$/.test(val);
        const isFractionBtn = FRACTION_INSERT_RE.test(val);

        if (state.input === '0' || state.input === 'Error' || (isResult && !isOperator)) {
            if (isFractionBtn) {
                state.input = val.trim();
            } else if (val === '.') {
                state.input = '0.';
            } else {
                state.input = val;
            }
            return;
        }

        if (isResult && isOperator) {
            state.input = '0' + val;
            return;
        }

        // Smart fraction insertion (e.g. ' 1/2"')
        if (isFractionBtn) {
            const frac = val.trim();
            // After 5", merge into "5 1/2""
            if (/\d"$/.test(state.input) && !/\d\/\d+"$/.test(state.input)) {
                state.input = state.input.slice(0, -1) + ' ' + frac;
                return;
            }
            // Start of sub-expression or after space
            if (/[+\-*÷/(\s]$/.test(state.input)) {
                state.input += frac;
                return;
            }
            state.input += ' ' + frac;
            return;
        }

        // Auto-space after feet marker when a digit starts inches (e.g. 5' + 6 -> 5' 6)
        if (/'$/.test(state.input) && /^\d/.test(val)) {
            state.input += ' ' + val;
            return;
        }

        // Avoid consecutive duplicate quote markers
        if ((val === "'" && state.input.endsWith("'")) || (val === '"' && state.input.endsWith('"'))) {
            return;
        }

        state.input += val;
    },

    backspace: () => {
        if (state.input === 'Error' || OUTPUT_SUFFIX_RE.test(state.input)) {
            state.input = '0';
            return;
        }
        const trimmed = state.input.slice(0, -1);
        state.input = trimmed.length > 0 ? trimmed.replace(/\s+$/, '') || '0' : '0';
    },

    toggleSign: () => {
        if (state.input === '0' || state.input === 'Error' || OUTPUT_SUFFIX_RE.test(state.input)) {
            return;
        }
        if (state.input.startsWith('-')) {
            state.input = state.input.slice(1);
        } else {
            state.input = '-' + state.input;
        }
    },

    calculateSqFt: () => {
        try {
            const val = evalToInches(state.input);
            const result = val / SQ_IN_PER_SQ_FT;
            const formatted = `${result.toFixed(2)} Sq Ft`;
            UI.logHistory(`SqFt: ${state.input} = ${formatted}`);
            state.input = formatted;
        } catch {
            state.input = 'Error';
        }
    },

    calculateSqM: () => {
        try {
            const val = evalToInches(state.input);
            const result = val * SQ_M_PER_SQ_IN;
            const formatted = `${result.toFixed(3)} Sq M`;
            UI.logHistory(`SqM: ${state.input} = ${formatted}`);
            state.input = formatted;
        } catch {
            state.input = 'Error';
        }
    },

    calculateCuYd: () => {
        try {
            const val = evalToInches(state.input);
            const result = val / CU_IN_PER_CU_YD;
            const formatted = `${result.toFixed(3)} Cu Yd`;
            UI.logHistory(`CuYd: ${state.input} = ${formatted}`);
            state.input = formatted;
        } catch {
            state.input = 'Error';
        }
    },

    calculateCuM: () => {
        try {
            const val = evalToInches(state.input);
            const result = val * CU_M_PER_CU_IN;
            const formatted = `${result.toFixed(3)} Cu M`;
            UI.logHistory(`CuM: ${state.input} = ${formatted}`);
            state.input = formatted;
        } catch {
            state.input = 'Error';
        }
    },

    calculateOC: () => {
        try {
            const val = evalToInches(state.input);
            if (!Number.isFinite(val) || val <= 0) {
                state.input = 'Error';
                return;
            }
            const explicitDiv = hasExplicitDivision(state.input);
            const count = explicitDiv
                ? Math.ceil(val) + 1
                : Math.ceil(val / DEFAULT_OC_SPACING_IN) + 1;
            const label = explicitDiv ? 'OC' : `OC (${DEFAULT_OC_SPACING_IN}")`;
            UI.logHistory(`${label}: ${state.input} = ${count} pcs`);
            state.input = `${count} pcs`;
        } catch {
            state.input = 'Error';
        }
    },

    calculate: () => {
        try {
            const isMetric = detectMetricInput(state.input);
            const result = evalToInches(state.input);
            const formatted = formatMeasurement(result, isMetric);
            UI.logHistory(`${state.input} = ${formatted}`);
            state.input = formatted;
        } catch {
            state.input = 'Error';
        }
    },
};
