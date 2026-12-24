import { state } from '../state.js';
import { UI } from '../ui.js';

export const MathEngine = {
    append: (val) => {
        if ((state.input === '0' || state.input === 'Error') && val !== '.' && !val.includes('Math')) {
            state.input = val;
        } else {
            state.input += val;
        }
    },
    backspace: () => {
        if (state.input.length > 1 && state.input !== 'Error') state.input = state.input.slice(0, -1);
        else state.input = '0';
    },
    toggleSign: () => {
        if (state.input !== '0' && state.input !== 'Error') {
            try { state.input = (eval(state.input) * -1).toString(); } 
            catch (e) { state.input = 'Error'; }
        }
    },
    sciFunc: (expressionTemplate) => {
        try {
            // Pre-evaluate input to get a single number x
            let xStr = state.input.replace(/×/g, '*').replace(/÷/g, '/').replace(/%/g, '/100');
            let x = eval(xStr);
            if (!isFinite(x)) throw new Error("Invalid Input");

            let evalString = expressionTemplate.replace('x', `(${x})`);
            let result = eval(evalString);
            
            if (!isFinite(result)) {
                state.input = 'Error';
            } else {
                state.input = result.toString();
                if(state.input.length > 12) state.input = parseFloat(state.input).toPrecision(10).replace(/\.?0+$/, '');
            }
        } catch (e) { state.input = 'Error'; }
    },
    calculate: () => {
        try {
            let evalStr = state.input.replace(/×/g, '*').replace(/÷/g, '/').replace(/%/g, '/100'); 
            // Basic sanitization: remove trailing operators
            evalStr = evalStr.replace(/[\+\-\*\/]+$/, '');
            
            let resultVal = eval(evalStr);
            if (!isFinite(resultVal)) {
                state.input = 'Error';
                return;
            }

            let result = resultVal.toString(); 
            if(result.length > 12) {
                if (result.includes('.')) result = parseFloat(result).toPrecision(10).replace(/\.?0+$/, '');
                else result = resultVal.toExponential(6);
            }
            
            UI.logHistory(`${state.input} = ${result}`);
            state.input = result;
        } catch (e) { state.input = 'Error'; }
    }
};