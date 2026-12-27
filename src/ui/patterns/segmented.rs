//! Styles of the segmented pill control (`ui-segmented`): a few equal choices
//! in one track. The forms that use it (feedback, student details) render
//! their own radio buttons with these classes.

pub(crate) const CSS: &str = ".ui-segmented{display:flex;gap:var(--space-xs);padding:var(--space-xs);border-radius:var(--radius-full);background:var(--c-surface-alt)}\
.ui-segmented__item::after{content:'';position:absolute;inset:-4px 0}\
.ui-segmented__item{position:relative;flex:1;display:flex;align-items:center;justify-content:center;gap:var(--space-xs);min-height:36px;border-radius:var(--radius-full);font-size:var(--fs-sm);font-weight:600;color:var(--c-text-secondary);transition:background 180ms ease,color 180ms ease}\
.ui-segmented__item--on{background:var(--c-primary-tint);color:var(--c-emphasis)}";
