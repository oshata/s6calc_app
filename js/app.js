import { state } from './state.js';
import { UI } from './ui.js';
import { MathEngine } from './engines/math.js';
import { GraphingEngine } from './engines/graphing.js';
import { ProgEngine } from './engines/programmer.js';
import { ConvertEngine } from './engines/converter.js';
import { ConstructionEngine } from './engines/construction.js';

// Register service worker in web/PWA mode only (skip inside Tauri/Electron)
if (!window.__TAURI__ && 'serviceWorker' in navigator && location.protocol.startsWith('http')) {
    window.addEventListener('load', () => {
        navigator.serviceWorker.register('./sw.js').catch(() => {});
    });
}

// Initialization
document.addEventListener('DOMContentLoaded', () => {
    UI.setupDragging();
    ConvertEngine.init();
    GraphingEngine.init();
    UI.resizeWindow(state.mode); // Initial resize
    
    // Global Click Listener (Event Delegation)
    document.body.addEventListener('click', (e) => {
        const actionEl = e.target.closest('[data-action]');
        
        if (!actionEl) {
            if (!e.target.closest('.side-panel')) {
                UI.closeMenu();
                UI.closeAllCustomMenus();
            }
            return;
        }

        if (!e.target.closest('.side-panel')) {
            UI.closeAllCustomMenus(); 
        }

        const action = actionEl.dataset.action;
        const value = actionEl.dataset.value;

        // UI Routing
        if (action === 'toggleMenu') { UI.toggleMenu(e); return; }
        if (action === 'closeApp') { UI.closeApp(); return; }
        if (action === 'openApp') { UI.openApp(); return; }
        if (action === 'toggleMinimize') { UI.toggleMinimize(); return; }
        if (action === 'toggleHistory') { UI.toggleHistory(); UI.closeMenu(); return; }
        if (action === 'showAbout') { UI.showAbout(); UI.closeMenu(); return; }
        if (action === 'deleteSelectedHistory') { 
            const selected = UI.getSelectedHistory();
            if (selected) UI.deleteSelectedHistory();
            else UI.deleteLastHistory();
            return; 
        }
        if (action === 'restoreHistory') {
            const raw = UI.getSelectedHistory();
            if (!raw) return;

            if (raw.startsWith('P: ')) {
                const lines = raw.split('\n');
                const eqPart = lines[0].substring(3).split('=');
                if (eqPart.length === 2) {
                    document.getElementById('graphEqLeft').value = eqPart[0].trim();
                    document.getElementById('graphEqRight').value = eqPart[1].trim();
                }
                const xMatch = lines[1].match(/X: (.*) to (.*)/);
                if (xMatch) {
                    document.getElementById('gXMin').value = xMatch[1];
                    document.getElementById('gXMax').value = xMatch[2];
                }
                const yMatch = lines[2].match(/Y: (.*) to (.*)/);
                if (yMatch) {
                    document.getElementById('gYMin').value = yMatch[1];
                    document.getElementById('gYMax').value = yMatch[2];
                }
                
                state.mode = 'graphing';
                document.getElementById('calcWindow').className = 'calculator mode-graphing';
                GraphingEngine.plot();
            }
            else if (raw.includes('=')) {
                const parts = raw.split('=');
                let inputPart = parts[0].trim();
                
                // Smart Mode Switching: Detect if input has units
                const isConvert = /[A-Z]{2,}/.test(inputPart); 

                if (isConvert && state.mode !== 'convert') {
                    state.mode = 'convert';
                    document.getElementById('calcWindow').className = 'calculator mode-convert';
                }

                if (state.mode === 'convert') {
                    inputPart = inputPart.split(' ')[0];
                }
                state.input = inputPart;
            } else {
                state.input = raw;
            }
            updateAllDisplays();
            return;
        }
        if (action === 'clearHistory') { UI.clearHistory(); return; }
        
        if (action === 'setMode') {
            state.mode = value;
            const cw = document.getElementById('calcWindow');
            cw.className = `calculator mode-${value}`;
            UI.resizeWindow(value); // Resize Electron window
            if(value === 'programmer') { 
                ProgEngine.setBase(10); 
                ProgEngine.setCharMode('none'); 
                ProgEngine.applyBinaryVisibility();
            }
            else if(value === 'convert') { state.input = '0'; }
            else if(value === 'graphing') { GraphingEngine.plot(); }
            UI.closeMenu();
            updateAllDisplays();
            return;
        }

        // Engine Routing
        routeEngineAction(action, value);
    });

    // Keyboard Support
    document.addEventListener('keydown', (e) => {
        const isInputFocused = ['INPUT', 'TEXTAREA'].includes(document.activeElement.tagName);

        if (['/', '*', '-', '+', 'Enter', 'Backspace', 'Escape'].includes(e.key)) {
            if (e.key === 'Enter' || e.key === 'Escape' || !isInputFocused) {
                e.preventDefault();
            }
        }

        if (e.key >= '0' && e.key <= '9') {
            if (!isInputFocused) {
                if (state.mode === 'programmer') {
                    if (parseInt(e.key) < state.base) routeEngineAction('append', e.key);
                } else {
                    routeEngineAction('append', e.key);
                }
            }
        }
        else if (e.key === '.') {
            if (!isInputFocused) routeEngineAction('append', '.');
        }
        else if (e.key === '+') {
            if (!isInputFocused) routeEngineAction('append', '+');
        }
        else if (e.key === '-') {
            if (!isInputFocused) routeEngineAction('append', '-');
        }
        else if (e.key === '*') {
            if (!isInputFocused) routeEngineAction('append', '*');
        }
        else if (e.key === '/') {
            if (!isInputFocused) routeEngineAction('append', '/');
        }
        else if (e.key === '(') {
            if (!isInputFocused) routeEngineAction('append', '(');
        }
        else if (e.key === ')') {
            if (!isInputFocused) routeEngineAction('append', ')');
        }
        else if (e.key === '%') {
            if (!isInputFocused) routeEngineAction('append', '%');
        }
        else if ((e.key === "'" || e.key === '"') && state.mode === 'construction') {
            if (!isInputFocused) {
                e.preventDefault();
                routeEngineAction('append', e.key);
            }
        }
        else if (e.key === 'Enter') {
            if (state.mode === 'programmer') routeEngineAction('calculateProg', null);
            else if (state.mode === 'graphing') routeEngineAction('plotGraph', null);
            else routeEngineAction('calculate', null);
        }
        else if (e.key === 'Backspace') {
            if (!isInputFocused) routeEngineAction('backspace', null);
        }
        else if (e.key === 'Escape') routeEngineAction('clearAll', null);
        
        // Programmer mode hex keys
        if (state.mode === 'programmer' && !isInputFocused) {
            const hexKey = e.key.toUpperCase();
            if (['A', 'B', 'C', 'D', 'E', 'F'].includes(hexKey)) {
                routeEngineAction('appendHex', hexKey);
            }
        }
    });
});

function routeEngineAction(action, value) {
    if (action === 'clearAll') {
        if (state.mode === 'graphing') { document.getElementById('graphEqRight').value = ''; GraphingEngine.plot(); }
        else { state.input = '0'; }
    }
    else if (action === 'append') {
        if (state.mode === 'graphing') GraphingEngine.append(value);
        else if (state.mode === 'construction') ConstructionEngine.append(value);
        else MathEngine.append(value);
    }
    else if (action === 'appendHex') { 
        if (state.mode === 'programmer' && state.base !== 16) return;
        MathEngine.append(value); 
    } 
    else if (action === 'backspace') {
        if (state.mode === 'graphing') GraphingEngine.backspace();
        else if (state.mode === 'construction') ConstructionEngine.backspace();
        else MathEngine.backspace();
    }
    else if (action === 'toggleSign') {
        if (state.mode === 'construction') ConstructionEngine.toggleSign();
        else MathEngine.toggleSign();
    }
    else if (action === 'sciFunc') {
        if (state.mode === 'graphing') GraphingEngine.sciFunc(value);
        else if (state.mode === 'programmer') { MathEngine.sciFunc(value); state.input = (eval(state.input) >>> 0).toString(state.base).toUpperCase(); }
        else MathEngine.sciFunc(value);
    }
    else if (action === 'calculate') {
        if (state.mode === 'convert') ConvertEngine.commit();
        else if (state.mode === 'construction') ConstructionEngine.calculate();
        else MathEngine.calculate();
    }
    
    // Mode specific
    else if (action === 'plotGraph') { GraphingEngine.commit(); }
    else if (action === 'setBase') { ProgEngine.setBase(value); }
    else if (action === 'setCharMode') { ProgEngine.setCharMode(value); }
    else if (action === 'toggleBinary') { ProgEngine.toggleBinary(); return; } 
    else if (action === 'flipBytes') { ProgEngine.flipBytes(value); }
    else if (action === 'progFunc') { ProgEngine.progFunc(value); }
    else if (action === 'calculateProg') { ProgEngine.calculate(); }
    else if (action === 'setConstUnit') { ConstructionEngine.setUnit(value); }
    else if (action === 'constTool') {
        if (value === 'sqft') ConstructionEngine.calculateSqFt();
        else if (value === 'sqm') ConstructionEngine.calculateSqM();
        else if (value === 'cuyd') ConstructionEngine.calculateCuYd();
        else if (value === 'cum') ConstructionEngine.calculateCuM();
        else if (value === 'oc') ConstructionEngine.calculateOC();
    }
    else if (action === 'swapUnits') { ConvertEngine.swap(); return; } 

    updateAllDisplays();
}

function updateAllDisplays() {
    if (state.mode === 'convert') { ConvertEngine.calculate(); }
    else { 
        UI.updateDisplay(state); 
        if (state.mode === 'programmer') ProgEngine.updateSubDisplays();
    }
}