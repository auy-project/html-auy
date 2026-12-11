// Fixture do gate `data-*`: todo nome declarado em spec/data.toml é usado no markup e lido aqui.
const root = document.querySelector("[data-a11y-contrast]");
const contrast = root.dataset.a11yContrast;
const scale = root.dataset.a11yFontScale;
const section = root.dataset.section;
const mask = document.querySelector("[data-mask]").dataset.mask;
const help = document.querySelector("[data-field-help]").dataset.fieldHelp;
const search = document.querySelector("[data-select-search]").dataset.selectSearch;
const actions = document.querySelector("[data-content-actions]").dataset.contentActions;
const upload = document.querySelector("[data-batch-upload]").dataset.batchUpload;
const editor = document.querySelector("[data-editor]").dataset.editor;
const analytics = document.querySelector("[data-analytics]").dataset.analytics;

export const dataContract = {
  contrast,
  scale,
  section,
  mask,
  help,
  search,
  actions,
  upload,
  editor,
  analytics,
};
