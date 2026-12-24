import { state } from '../state.js';

export const ProgEngine = {
    setBase: (base) => {
        let decimalValue = 0n;
        try {
            let cleanInput = state.input.split(/[^0-9A-F]/i)[0] || '0';
            if (state.base === 16) decimalValue = BigInt("0x" + cleanInput);
            else if (state.base === 8) decimalValue = BigInt("0o" + cleanInput);
            else decimalValue = BigInt(cleanInput);
        } catch(e) { decimalValue = 0n; }

        state.base = parseInt(base);
        state.input = decimalValue.toString(state.base).toUpperCase();
        
        [8, 10, 16].forEach(b => {
            const btn = document.getElementById(`btnBase${b}`);
            if (btn) btn.classList.remove('prog-active');
        });
        const activeBtn = document.getElementById(`btnBase${base}`);
        if (activeBtn) activeBtn.classList.add('prog-active');
        
        document.querySelectorAll('.hex-btn').forEach(btn => { 
            btn.disabled = (state.base !== 16); 
        });
        ProgEngine.updateSubDisplays();
    },
    setCharMode: (mode) => {
        if (state.charMode === mode) state.charMode = 'none';
        else state.charMode = mode;

        ProgEngine.updateSubDisplays();
        
        ['Ascii', 'Unicode'].forEach(m => {
            const btn = document.getElementById(`btnChar${m}`);
            if (btn) btn.classList.remove('prog-active');
        });

        if (state.charMode !== 'none') {
            const activeBtn = document.getElementById(`btnChar${state.charMode.charAt(0).toUpperCase() + state.charMode.slice(1)}`);
            if (activeBtn) activeBtn.classList.add('prog-active');
        }
    },
    toggleBinary: () => {
        state.showBinary = !state.showBinary;
        ProgEngine.applyBinaryVisibility();
    },
    applyBinaryVisibility: () => {
        const binDisp = document.getElementById('binaryDisplay');
        if (binDisp) {
            if (state.showBinary) {
                binDisp.classList.remove('hidden');
                document.getElementById('btnToggleBin').classList.add('prog-active');
            } else {
                binDisp.classList.add('hidden');
                document.getElementById('btnToggleBin').classList.remove('prog-active');
            }
        }
    },
    flipBytes: (size) => {
        let val = 0n;
        try {
            let cleanInput = state.input.split(/[^0-9A-F]/i)[0] || '0';
            if (state.base === 16) val = BigInt("0x" + cleanInput);
            else if (state.base === 8) val = BigInt("0o" + cleanInput);
            else val = BigInt(cleanInput);
        } catch(e) { val = 0n; }

        let flipped = 0n;
        if (size === "8") {
            for (let i = 0n; i < 64n; i += 8n) {
                let byte = (val >> i) & 0xFFn;
                let fByte = 0n;
                for (let j = 0n; j < 8n; j++) {
                    if (byte & (1n << j)) fByte |= (1n << (7n - j));
                }
                flipped |= (fByte << i);
            }
        } else if (size === "16") {
            for (let i = 0n; i < 64n; i += 16n) {
                let word = (val >> i) & 0xFFFFn;
                let fWord = ((word & 0xFFn) << 8n) | ((word & 0xFF00n) >> 8n);
                flipped |= (fWord << i);
            }
        } else {
            for (let i = 0n; i < 8n; i++) {
                let byte = (val >> (i * 8n)) & 0xFFn;
                flipped |= (byte << ((7n - i) * 8n));
            }
        }
        state.input = flipped.toString(state.base).toUpperCase();
        ProgEngine.updateSubDisplays();
    },
    progFunc: (func) => {
        if (['not', 'neg'].includes(func)) {
            let val = 0n;
            try {
                let cleanInput = state.input.split(/[^0-9A-F]/i)[0] || '0';
                if (state.base === 16) val = BigInt("0x" + cleanInput);
                else if (state.base === 8) val = BigInt("0o" + cleanInput);
                else val = BigInt(cleanInput);
            } catch(e) { val = 0n; }

            if (func === 'not') val = ~val & 0xFFFFFFFFFFFFFFFFn;
            if (func === 'neg') val = (-val) & 0xFFFFFFFFFFFFFFFFn;
            
            state.input = val.toString(state.base).toUpperCase();
        } else if (['nor', 'rol', 'ror', 'shl', 'shr'].includes(func)) {
            const opMap = { 'nor': ' NOR ', 'shl': ' << ', 'shr': ' >> ', 'rol': ' ROL ', 'ror': ' ROR ' };
            state.input += opMap[func];
        }
        ProgEngine.updateSubDisplays();
    },
    calculate: () => {
        try {
            let evalStr = state.input.replace(/×/g, '*').replace(/÷/g, '/');
            
            // 1. Convert numbers based on current base BEFORE handling word-based operators
            if (state.base !== 10) {
                evalStr = evalStr.replace(/[0-9A-F]+/gi, (m) => {
                    // Don't convert if it's likely an operator part (though none are hex)
                    return parseInt(m, state.base).toString();
                });
            }

            // 2. Handle Custom Operators
            // NOR: a NOR b = ~(a | b)
            evalStr = evalStr.replace(/(\d+)\s+NOR\s+(\d+)/gi, (m, a, b) => `~(${a} | ${b})`);
            
            // 3. Eval and Safely convert to BigInt (clipping to 64-bit)
            let result = eval(evalStr);
            let bigResult = BigInt(Math.trunc(result));
            state.input = (bigResult & 0xFFFFFFFFFFFFFFFFn).toString(state.base).toUpperCase();
        } catch (e) { 
            console.error("Prog calc error:", e);
            state.input = 'Error'; 
        }
        ProgEngine.updateSubDisplays();
    },
    updateSubDisplays: () => {
        let bigVal = 0n;
        try {
            let cleanInput = state.input.split(/[^0-9A-F]/i)[0]; 
            if (state.base === 16) bigVal = BigInt("0x" + (cleanInput || '0'));
            else if (state.base === 8) bigVal = BigInt("0o" + (cleanInput || '0'));
            else bigVal = BigInt(cleanInput || '0');
        } catch(e) { bigVal = 0n; }
        
        let binStr = (bigVal & 0xFFFFFFFFFFFFFFFFn).toString(2).padStart(64, '0');
        let html = '';
        const labels = { 0: '63', 16: '47', 31: '32', 32: '31', 48: '15', 63: '0' };

        for(let row=0; row<2; row++) {
            html += '<div class="bin-row">';
            for(let n=0; n<8; n++) {
                html += '<div class="bin-group">';
                for(let b=0; b<4; b++) {
                    let idx = (row*32) + (n*4) + b;
                    let label = labels[idx] || '';
                    let labelClass = (idx === 31 || idx === 63) ? 'label-right' : 'label-left';
                    let labelHtml = label ? `<div class="bin-bit-label ${labelClass}">${label}</div>` : '';
                    html += `<div class="bin-bit-container"><div class="bin-bit">${binStr[idx]}</div>${labelHtml}</div>`;
                }
                html += '</div>';
            }
            html += '</div>';
        }

        const binDisp = document.getElementById('binaryDisplay');
        if (binDisp) binDisp.innerHTML = html;

        const charDisp = document.getElementById('charDisplay');
        if (charDisp) {
            let charVal = Number(bigVal & 0x1FFFFFn); 
            if (state.charMode === 'none') {
                charDisp.classList.add('hidden');
                charDisp.innerText = "";
            } else {
                charDisp.classList.remove('hidden');
                if (state.charMode === 'ascii') {
                    charDisp.innerText = (charVal>=32 && charVal<=126) ? `ASCII: '${String.fromCharCode(charVal)}'` : `ASCII: [Control/Invalid]`;
                } else if (state.charMode === 'unicode') {
                    try {
                        charDisp.innerText = `U+${charVal.toString(16).toUpperCase().padStart(4, '0')} : '${String.fromCodePoint(charVal)}'`;
                    } catch(e) { charDisp.innerText = "Unicode: [Invalid]"; }
                }
            }
        }
    }
};