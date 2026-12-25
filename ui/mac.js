'use strict';
/* Отличия Mac: клавиша ⌘ вместо Ctrl, а F1, F9 и F11 там заняты системой, поэтому у них есть замена. */
const MAC = /^Mac/.test(navigator.platform);
const keys = s => MAC ? s.replace(/Ctrl\+/g, '⌘').replace('F11', '⌃⌘F').replace('F9', '⌘2').replace('F1', '⌘/').replace('Backspace', '⌫') : s;
