export function getComposerSizing({ scrollHeight, lineHeight, verticalPadding = 0, maxLines = 9 }) {
  const measuredHeight = Number.isFinite(Number(scrollHeight)) ? Math.max(0, Number(scrollHeight)) : 0;
  const measuredLineHeight = Number.isFinite(Number(lineHeight)) && Number(lineHeight) > 0
    ? Number(lineHeight)
    : 20;
  const padding = Number.isFinite(Number(verticalPadding)) ? Math.max(0, Number(verticalPadding)) : 0;
  const lines = Number.isFinite(Number(maxLines)) ? Math.max(1, Math.floor(Number(maxLines))) : 9;
  const maxHeight = measuredLineHeight * lines + padding;
  return {
    height: Math.min(measuredHeight, maxHeight),
    maxHeight,
    scrollable: measuredHeight > maxHeight
  };
}
