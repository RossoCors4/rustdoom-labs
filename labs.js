// Turns <script type="text/plain" class="code" data-file="..."> blocks into code blocks with a copy button.
// (Using script/plain means the code never needs HTML escaping, so what you see is exactly what is in the file.)
document.addEventListener('DOMContentLoaded', () => {
  document.querySelectorAll('script.code').forEach((s) => {
    const wrap = document.createElement('div');
    wrap.className = 'codeblock';
    if (s.dataset.file) {
      const head = document.createElement('div');
      head.className = 'codefile';
      head.textContent = s.dataset.file;
      wrap.appendChild(head);
    }
    const pre = document.createElement('pre');
    const code = document.createElement('code');
    code.textContent = s.textContent.replace(/^\n/, '').replace(/\s+$/, '') + '\n';
    pre.appendChild(code);
    wrap.appendChild(pre);
    const btn = document.createElement('button');
    btn.className = 'copy';
    btn.textContent = 'Copy';
    btn.onclick = () => {
      navigator.clipboard.writeText(code.textContent);
      btn.textContent = 'Copied';
      setTimeout(() => (btn.textContent = 'Copy'), 1200);
    };
    wrap.appendChild(btn);
    s.replaceWith(wrap);
  });

  // Remember ticked checklist items in this browser.
  document.querySelectorAll('input[type=checkbox][data-id]').forEach((cb) => {
    const key = 'rustdoom:' + location.pathname + ':' + cb.dataset.id;
    cb.checked = localStorage.getItem(key) === '1';
    cb.onchange = () => localStorage.setItem(key, cb.checked ? '1' : '0');
  });
});
