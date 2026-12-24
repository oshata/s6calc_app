export const UI = {
    toggleMenu: (event) => {
        event.stopPropagation();
        const menu = document.getElementById('appMenu');
        menu.style.display = menu.style.display === 'flex' ? 'none' : 'flex';
    },
    closeMenu: () => { 
        const menu = document.getElementById('appMenu');
        if (menu) menu.style.display = 'none'; 
    },
    closeAllCustomMenus: () => {
        document.querySelectorAll('.select-menu').forEach(m => m.classList.remove('open'));
    },
    closeApp: () => { 
        if (window.__TAURI__) {
            window.__TAURI__.window.getCurrentWindow().close();
        } else if (window.process && window.process.type === 'renderer') {
            const { ipcRenderer } = require('electron');
            ipcRenderer.send('window-close');
        } else {
            document.getElementById('appWrapper').style.display = 'none'; 
            document.getElementById('desktopIcon').style.display = 'block'; 
        }
    },
    openApp: () => { 
        document.getElementById('appWrapper').style.display = 'flex'; 
        document.getElementById('desktopIcon').style.display = 'none'; 
    },
    toggleMinimize: () => { 
        if (window.__TAURI__) {
            window.__TAURI__.window.getCurrentWindow().minimize();
        } else if (window.process && window.process.type === 'renderer') {
            const { ipcRenderer } = require('electron');
            ipcRenderer.send('window-minimize');
        } else {
            document.getElementById('calcWindow').classList.toggle('minimized'); 
        }
    },
    resizeWindow: (mode) => {
        if (window.__TAURI__ || (window.process && window.process.type === 'renderer')) {
            const hasHistory = document.getElementById('historyDrawer').classList.contains('open');
            const widths = {
                basic: 280,
                scientific: 640,
                programmer: 520,
                graphing: 360,
                convert: 280,
                construction: 640
            };
            const heights = {
                basic: 480,
                scientific: 520, 
                programmer: 620,
                graphing: 720, 
                convert: 640,
                construction: 520
            };
            
            const w = widths[mode] || 280;
            const h = heights[mode] || 480;
            const finalWidth = hasHistory ? w + 280 : w + 20;
            const finalHeight = h + 40;

            if (window.__TAURI__) {
                const { getCurrentWindow, LogicalSize } = window.__TAURI__.window;
                getCurrentWindow().setSize(new LogicalSize(Math.round(finalWidth), Math.round(finalHeight)));
            } else {
                const { ipcRenderer } = require('electron');
                ipcRenderer.send('resize-window', w, h, hasHistory);
            }
        }
    },
    toggleHistory: () => { 
        document.getElementById('historyDrawer').classList.toggle('open'); 
        // Force immediate resize to handle history drawer opening
        const currentMode = document.getElementById('calcWindow').className.split('mode-')[1];
        UI.resizeWindow(currentMode || 'basic');
    },
    showAbout: () => {
        alert("S6 Calc\nVersion 1.1.0\n\nBy Luke Rose 2026\nMIT Open Source");
    },
    clearHistory: () => { document.getElementById('historyList').innerHTML = ''; },
    logHistory: (entry) => {
        const list = document.getElementById('historyList');
        const div = document.createElement('div');
        div.className = 'history-entry';
        div.dataset.raw = entry; // Store raw text for restoration
        // Use innerHTML to allow <br> for multi-line logs from graphing; preserve fraction slashes
        div.innerHTML = entry.replace(/\n/g, '<br>').replace(/\*/g, '×').replace(/(?<!\d)\/(?!\d)/g, '÷');
        
        div.addEventListener('click', () => {
            document.querySelectorAll('.history-entry').forEach(e => e.classList.remove('selected'));
            div.classList.add('selected');
        });

        list.prepend(div);
    },
    getSelectedHistory: () => {
        const selected = document.querySelector('.history-entry.selected');
        return selected ? selected.dataset.raw : null;
    },
    deleteSelectedHistory: () => {
        const selected = document.querySelector('.history-entry.selected');
        if (selected) selected.remove();
    },
    deleteLastHistory: () => {
        const list = document.getElementById('historyList');
        if (list && list.firstChild) list.firstChild.remove();
    },
    updateDisplay: (state) => {
        let visualStr = state.input.replace(/Math\.PI/g, 'π').replace(/Math\.E/g, 'e').replace(/\*/g, '×');
        if (state.mode !== 'construction') {
            visualStr = visualStr.replace(/\//g, '÷');
        }
        document.getElementById('display').innerText = visualStr;
    },
    setupDragging: () => {
        let isDragging = false, offsetX, offsetY;
        const appWrapper = document.getElementById('appWrapper');
        document.getElementById('dragHandle').addEventListener('mousedown', (e) => {
            isDragging = true;
            const rect = appWrapper.getBoundingClientRect();
            offsetX = e.clientX - rect.left;
            offsetY = e.clientY - rect.top;
        });
        document.addEventListener('mousemove', (e) => {
            if (!isDragging) return;
            appWrapper.style.left = (e.clientX - offsetX) + 'px';
            appWrapper.style.top = (e.clientY - offsetY) + 'px';
            appWrapper.style.margin = '0'; 
        });
        document.addEventListener('mouseup', () => { isDragging = false; });
    }
};