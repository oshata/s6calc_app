import { state } from '../state.js';
import { UI } from '../ui.js';

const convertData = {
    length: { MI: 1609.34, KM: 1000, M: 1, CM: 0.01, FT: 0.3048, IN: 0.0254 },
    weight: { LB: 0.453592, KG: 1, OZ: 0.0283495, G: 0.001 },
    area: { "M²": 1, "KM²": 1000000, "MI²": 2589988.11, "FT²": 0.092903, AC: 4046.86, HA: 10000 },
    volume: { L: 1, ML: 0.001, "M³": 1000, GAL: 3.78541, QT: 0.946353, PT: 0.473176, CUP: 0.236588 },
    speed: { "M/S": 1, "KM/H": 0.277778, MPH: 0.44704, KNOT: 0.514444 },
    temperature: { C: 1, F: 1, K: 1 }, // Special handling in calculate
    time: { S: 1, MIN: 60, HR: 3600, DAY: 86400, WK: 604800, YR: 31536000 },
    data: { B: 1, KB: 1024, MB: 1048576, GB: 1073741824, TB: 1099511627776 },
    energy: { J: 1, CAL: 4.184, WH: 3600, EV: 1.60218e-19 },
    force: { N: 1, LBF: 4.44822, KGF: 9.80665 },
    power: { W: 1, HP: 745.7, KW: 1000 },
    pressure: { PA: 1, BAR: 100000, PSI: 6894.76, ATM: 101325 },
    angle: { DEG: 1, RAD: 57.2958, GRAD: 0.9 },
    currency: { 
        USD: 1, 
        EUR: 1.082, 
        GBP: 1.271, 
        JPY: 0.00641, 
        CAD: 0.733, 
        AUD: 0.665, 
        CHF: 1.095, 
        CNY: 0.138,
        INR: 0.012
    } // Static fallback (USD per unit)
};

export const ConvertEngine = {
    state: {
        category: 'length',
        from: '',
        to: ''
    },
    init: () => {
        // Toggle menus
        ['convCategoryBox', 'convFromBox', 'convToBox'].forEach(id => {
            const box = document.getElementById(id);
            if (!box) return;
            box.addEventListener('click', (e) => {
                e.stopPropagation();
                const menu = box.querySelector('.select-menu');
                const isOpen = menu.classList.contains('open');
                
                // Close others
                document.querySelectorAll('.select-menu').forEach(m => m.classList.remove('open'));
                document.querySelectorAll('.custom-select').forEach(s => s.classList.remove('menu-open'));
                
                if (!isOpen) {
                    menu.classList.add('open');
                    box.classList.add('menu-open');
                }
            });
        });

        // Category selection
        const catMenu = document.getElementById('convCategoryMenu');
        if (catMenu) {
            catMenu.querySelectorAll('div').forEach(item => {
                item.addEventListener('click', async (e) => {
                    const val = item.dataset.value;
                    ConvertEngine.state.category = val;
                    document.getElementById('convCategoryTrigger').innerText = item.innerText;
                    
                    if (val === 'currency') {
                        document.getElementById('convCategoryTrigger').innerText = "Currency (Updating...)";
                        await ConvertEngine.updateCurrencyRates();
                        document.getElementById('convCategoryTrigger').innerText = "Currency";
                    }
                    
                    ConvertEngine.populate();
                    document.getElementById('convCategoryBox').classList.remove('menu-open');
                });
            });
        }

        ConvertEngine.populate();
    },
    updateCurrencyRates: async () => {
        try {
            const response = await fetch('https://api.frankfurter.app/latest?from=USD');
            const data = await response.json();
            if (data && data.rates) {
                // Formula is (val * from) / to
                // Units must be stored as 'base per unit' (USD per unit).
                // API gives 'unit per USD'. JPY: 150 means 1 USD = 150 JPY.
                // So 1 JPY = 1/150 USD.
                const invertedRates = { USD: 1 };
                for (let code in data.rates) {
                    invertedRates[code] = 1 / data.rates[code];
                }
                convertData.currency = invertedRates;
            }
        } catch (e) {
            console.error("Failed to fetch currency rates:", e);
        }
    },
    populate: () => {
        const cat = ConvertEngine.state.category;
        const fromMenu = document.getElementById('convFromMenu');
        const toMenu = document.getElementById('convToMenu');
        if (!fromMenu || !toMenu) return;
        
        fromMenu.innerHTML = ''; 
        toMenu.innerHTML = '';
        
        const units = Object.keys(convertData[cat]).sort();
        units.forEach((unit, idx) => {
            const fDiv = document.createElement('div');
            fDiv.innerText = unit;
            fDiv.dataset.value = unit;
            fDiv.addEventListener('click', () => {
                ConvertEngine.state.from = unit;
                document.getElementById('convFromTrigger').innerText = unit;
                ConvertEngine.calculate();
            });
            fromMenu.appendChild(fDiv);

            const tDiv = document.createElement('div');
            tDiv.innerText = unit;
            tDiv.dataset.value = unit;
            tDiv.addEventListener('click', () => {
                ConvertEngine.state.to = unit;
                document.getElementById('convToTrigger').innerText = unit;
                ConvertEngine.calculate();
            });
            toMenu.appendChild(tDiv);
        });

        ConvertEngine.state.from = units[0];
        ConvertEngine.state.to = units[1] || units[0];
        document.getElementById('convFromTrigger').innerText = ConvertEngine.state.from;
        document.getElementById('convToTrigger').innerText = ConvertEngine.state.to;
        
        ConvertEngine.calculate();
    },
    swap: () => {
        let temp = ConvertEngine.state.from;
        ConvertEngine.state.from = ConvertEngine.state.to;
        ConvertEngine.state.to = temp;
        document.getElementById('convFromTrigger').innerText = ConvertEngine.state.from;
        document.getElementById('convToTrigger').innerText = ConvertEngine.state.to;
        ConvertEngine.calculate();
    },
    calculate: () => {
        const fromDisp = document.getElementById('convDisplayFrom');
        const toDisp = document.getElementById('convDisplayTo');
        const fromLabel = document.getElementById('convLabelFrom');
        const toLabel = document.getElementById('convLabelTo');
        if (!fromDisp || !toDisp || !fromLabel || !toLabel) return;
        
        const cat = ConvertEngine.state.category;
        const fromUnit = ConvertEngine.state.from;
        const toUnit = ConvertEngine.state.to;

        let visualInput = state.input.replace(/Math\.PI/g, 'π').replace(/Math\.E/g, 'e').replace(/\*/g, '×').replace(/\//g, '÷');
        fromDisp.innerText = `${visualInput} ${fromUnit}`;
        
        let val = 0;
        try { 
            let evalStr = state.input.replace(/×/g, '*').replace(/÷/g, '/').replace(/%/g, '/100');
            evalStr = evalStr.replace(/[\+\-\*\/\&\|\^\<\>]+$/, '');
            val = eval(evalStr || '0'); 
        } 
        catch(e) { 
            val = parseFloat(state.input) || 0; 
        }

        fromLabel.innerText = "IN";
        toLabel.innerText = "OUT";

        if(isNaN(val)) { toDisp.innerText = `0.00 ${toUnit}`; return; }
        
        if (!convertData[cat] || !convertData[cat][fromUnit] || !convertData[cat][toUnit]) {
            toDisp.innerText = `0.00 ${toUnit}`;
            return;
        }

        let finalVal = 0;
        if (cat === 'temperature') {
            let celsius = val;
            if (fromUnit === 'F') celsius = (val - 32) * 5/9;
            else if (fromUnit === 'K') celsius = val - 273.15;

            finalVal = celsius;
            if (toUnit === 'F') finalVal = (celsius * 9/5) + 32;
            else if (toUnit === 'K') finalVal = celsius + 273.15;
        } else {
            finalVal = (val * convertData[cat][fromUnit]) / convertData[cat][toUnit];
        }

        // Adaptive precision: capped at 3 decimals (0.1 cent) for currency
        let precision = 4;
        if (cat === 'currency') {
            if (finalVal >= 10) precision = 2;
            else precision = 3;
        }

        let resultStr = parseFloat(finalVal.toFixed(precision)).toString();
        // If not currency and result is very small, use exponential
        if (cat !== 'currency' && finalVal !== 0 && Math.abs(finalVal) < 0.0001) {
            resultStr = finalVal.toExponential(4);
        }
        toDisp.innerText = `${resultStr} ${toUnit}`;
    },
    commit: () => {
        let val = 0;
        try { 
            let evalStr = state.input.replace(/×/g, '*').replace(/÷/g, '/').replace(/%/g, '/100');
            evalStr = evalStr.replace(/[\+\-\*\/\&\|\^\<\>]+$/, '');
            val = eval(evalStr || '0'); 
        } 
        catch(e) { 
            val = parseFloat(state.input) || 0; 
        }
        
        const res = document.getElementById('convDisplayTo').innerText;
        // Log the evaluated value if the input was an expression
        let visualInput = state.input;
        if (state.input.match(/[\+\-\*\/%]/)) visualInput = val.toString();
        
        UI.logHistory(`${visualInput} ${ConvertEngine.state.from} = ${res}`);
        
        state.input = val.toString();
        ConvertEngine.calculate();
    }
};