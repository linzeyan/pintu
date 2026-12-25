// Minimal HTML fixture matching index.html structure.
// Imported by both test files to set up the DOM before importing main.js.

export function setupDOM() {
  document.body.innerHTML = `
    <header>
      <nav class="tab-bar">
        <button class="tab-btn active" data-tab="coloring" data-i18n="tab.coloring">Coloring Page</button>
        <button class="tab-btn" data-tab="puzzle" data-i18n="tab.puzzle">Puzzle Effect</button>
      </nav>
      <div class="lang-switch">
        <label for="lang-select" data-i18n="lang.label">Language</label>
        <select id="lang-select">
          <option value="en">English</option>
          <option value="zh-TW">繁體中文</option>
        </select>
      </div>
    </header>
    <main>
      <div id="drop-zone">
        <span id="drop-label" data-i18n-html="drop.label">Drop here</span>
        <img id="input-img" hidden data-i18n-alt="img.inputAlt" />
      </div>
      <input id="file-input" type="file" hidden />
      <div id="output-area">
        <img id="output-img" hidden data-i18n-alt="img.outputAlt" />
        <div id="spinner" hidden></div>
      </div>
      <button id="download-btn" disabled data-i18n="action.download">Download</button>
      <p id="error-msg" hidden></p>
      <section id="params-section" hidden>
        <div class="tab-panel" data-tab="coloring">
          <input type="range" id="blur_sigma" value="1.4" />
          <span id="blur_sigma-val">1.4</span>
          <input type="range" id="edge_low" value="0.2" />
          <span id="edge_low-val">0.2</span>
          <input type="range" id="edge_high" value="0.6" />
          <span id="edge_high-val">0.6</span>
          <input type="hidden" id="line_thickness" value="1" />
          <button class="thickness-btn active" data-val="1">1</button>
          <button class="thickness-btn" data-val="2">2</button>
          <input type="checkbox" id="invert" checked />
        </div>
        <div class="tab-panel" data-tab="puzzle" hidden>
          <input type="range" id="rows" value="4" />
          <span id="rows-val">4</span>
          <input type="range" id="cols" value="6" />
          <span id="cols-val">6</span>
          <input type="range" id="tab_size" value="0.3" />
          <span id="tab_size-val">0.3</span>
          <input type="range" id="complexity" value="0.35" />
          <span id="complexity-val">0.35</span>
          <input type="range" id="border_width" value="2.0" />
          <span id="border_width-val">2</span>
          <input type="color" id="border_color" value="#333333" />
          <input type="range" id="shadow_strength" value="0.3" />
          <span id="shadow_strength-val">0.3</span>
          <input type="range" id="jitter" value="0.0" />
          <span id="jitter-val">0</span>
        </div>
      </section>
    </main>
    <footer>
      <a href="#" data-i18n="footer.sponsor" data-i18n-href="footer.sponsorUrl">Sponsor</a>
    </footer>
  `;
}
