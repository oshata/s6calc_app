import { state } from '../state.js';
import { UI } from '../ui.js';

export const GraphingEngine = {
    lastFocusedInput: null,
    init: () => {
        const boundIds = ['gXMin', 'gXMax', 'gYMin', 'gYMax', 'graphEqRight', 'graphEqLeft'];
        boundIds.forEach(id => {
            const el = document.getElementById(id);
            if (el) {
                el.addEventListener('focus', () => {
                    GraphingEngine.lastFocusedInput = el;
                });
                el.addEventListener('input', () => GraphingEngine.plot());
                if (el.tagName === 'INPUT') {
                    el.addEventListener('keyup', (e) => {
                        if (e.key === 'Enter') GraphingEngine.commit();
                    });
                }
            }
        });
        GraphingEngine.lastFocusedInput = document.getElementById('graphEqRight');
    },
    append: (val) => {
        const target = GraphingEngine.lastFocusedInput || document.getElementById('graphEqRight');
        if (document.activeElement.tagName !== 'INPUT') {
            target.value += val;
        }
        GraphingEngine.plot();
    },
    backspace: () => {
        const target = GraphingEngine.lastFocusedInput || document.getElementById('graphEqRight');
        if (document.activeElement.tagName !== 'INPUT') {
            target.value = target.value.slice(0, -1);
        }
        GraphingEngine.plot();
    },
    sciFunc: (template) => {
        const target = GraphingEngine.lastFocusedInput || document.getElementById('graphEqRight');
        let funcStr = template.replace('(x)', '(').replace('Math.', '');
        target.value += funcStr;
        GraphingEngine.plot();
    },
    commit: () => {
        let leftEq = document.getElementById('graphEqLeft').value.trim();
        let rightEq = document.getElementById('graphEqRight').value.trim();
        let xMin = parseFloat(document.getElementById('gXMin').value);
        let xMax = parseFloat(document.getElementById('gXMax').value);
        let yMin = parseFloat(document.getElementById('gYMin').value);
        let yMax = parseFloat(document.getElementById('gYMax').value);

        if (isNaN(xMin)) xMin = -10;
        if (isNaN(xMax)) xMax = 10;
        if (isNaN(yMin)) yMin = -10;
        if (isNaN(yMax)) yMax = 10;

        UI.logHistory(`P: ${leftEq} = ${rightEq}\nX: ${xMin} to ${xMax}\nY: ${yMin} to ${yMax}`);
        GraphingEngine.plot();
    },
    plot: () => {
        const canvas = document.getElementById('graphCanvas');
        if (!canvas) return;
        const ctx = canvas.getContext('2d');
        const width = canvas.width;
        const height = canvas.height;
        
        ctx.fillStyle = '#ffffff'; ctx.fillRect(0, 0, width, height);
        
        ctx.strokeStyle = '#aaaaaa'; ctx.lineWidth = 2; ctx.setLineDash([4, 4]);
        ctx.beginPath();
        ctx.moveTo(0, height / 2); ctx.lineTo(width, height / 2);
        ctx.moveTo(width / 2, 0); ctx.lineTo(width / 2, height);
        ctx.stroke(); ctx.setLineDash([]); 
        
        let xMin = parseFloat(document.getElementById('gXMin').value);
        let xMax = parseFloat(document.getElementById('gXMax').value);
        let yMin = parseFloat(document.getElementById('gYMin').value);
        let yMax = parseFloat(document.getElementById('gYMax').value);

        if (isNaN(xMin)) xMin = -10;
        if (isNaN(xMax)) xMax = 10;
        if (isNaN(yMin)) yMin = -10;
        if (isNaN(yMax)) yMax = 10;

        if(xMin >= xMax) xMax = xMin + 1;
        if(yMin >= yMax) yMax = yMin + 1;

        let leftEq = document.getElementById('graphEqLeft').value.trim().toLowerCase();
        let rawRight = document.getElementById('graphEqRight').value;
        
        let parsedRight = rawRight
            .replace(/([0-9])x/gi, '$1*x')
            .replace(/([0-9])y/gi, '$1*y')
            .replace(/\^/g, '**')
            .replace(/sin\(/gi, 'Math.sin(')
            .replace(/cos\(/gi, 'Math.cos(')
            .replace(/tan\(/gi, 'Math.tan(')
            .replace(/log\(/gi, 'Math.log10(')
            .replace(/ln\(/gi, 'Math.log(')
            .replace(/pi/gi, 'Math.PI')
            .replace(/e/gi, 'Math.E');
        
        let isXFunction = (leftEq === 'x'); 

        ctx.strokeStyle = '#000000'; ctx.lineWidth = 2; ctx.beginPath();
        let firstPoint = true;

        const range = isXFunction ? height : width;
        for(let p = 0; p <= range; p++) {
            try {
                if (isXFunction) {
                    let mathY = yMax - (p / height) * (yMax - yMin);
                    let mathX = eval(parsedRight.replace(/y/gi, `(${mathY})`));
                    if (!isFinite(mathX)) { firstPoint = true; continue; }
                    let px = ((mathX - xMin) / (xMax - xMin)) * width;
                    if(firstPoint) { ctx.moveTo(px, p); firstPoint = false; } else { ctx.lineTo(px, p); }
                } else {
                    let mathX = xMin + (p / width) * (xMax - xMin);
                    let mathY = eval(parsedRight.replace(/x/gi, `(${mathX})`));
                    if (!isFinite(mathY)) { firstPoint = true; continue; }
                    let py = height - ((mathY - yMin) / (yMax - yMin)) * height;
                    if(firstPoint) { ctx.moveTo(p, py); firstPoint = false; } else { ctx.lineTo(p, py); }
                }
            } catch(e) { firstPoint = true; }
        }
        ctx.stroke();
    }
};