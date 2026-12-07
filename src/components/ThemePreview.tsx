import { hexToChannels, type ThemePalette, type ThemeStyle } from '../services/themePresets';

interface ThemePreviewProps {
  palette: ThemePalette;
  style: ThemeStyle;
}

/**
 * Miniature dark dashboard drawn from a palette rather than from the live CSS
 * variables, so a preset can be previewed before it is applied.
 */
export function ThemePreview({ palette, style }: ThemePreviewProps) {
  const isGlass = style === 'glass';

  const shellShadow = isGlass
    ? '0 10px 24px -12px rgba(0, 0, 0, 0.75), inset 0 1px 0 rgba(255, 255, 255, 0.08)'
    : '0 8px 18px -12px rgba(0, 0, 0, 0.65)';

  const gloss = isGlass
    ? 'linear-gradient(160deg, rgba(255, 255, 255, 0.06), transparent 55%)'
    : undefined;

  const panelFill = isGlass ? `rgb(${hexToChannels(palette.panel)} / 0.62)` : palette.panel;

  const tileFill = isGlass ? `rgb(${hexToChannels(palette.elevated)} / 0.55)` : palette.elevated;

  const borderColor = isGlass ? 'rgba(255, 255, 255, 0.11)' : 'rgba(255, 255, 255, 0.07)';

  return (
    <div
      className="relative h-full w-full overflow-hidden"
      style={{ backgroundColor: palette.app, backgroundImage: palette.background }}
      aria-hidden="true"
    >
      <div
        className="absolute inset-[7%] flex gap-[3%] overflow-hidden rounded-[6px]"
        style={{
          backgroundColor: panelFill,
          backgroundImage: gloss,
          boxShadow: shellShadow,
          border: `1px solid ${borderColor}`,
          backdropFilter: isGlass ? 'blur(10px) saturate(135%)' : undefined,
          WebkitBackdropFilter: isGlass ? 'blur(10px) saturate(135%)' : undefined,
        }}
      >
        {/* Navigation rail */}
        <div
          className="flex h-full w-[19%] flex-col gap-[7%] p-[6%]"
          style={{
            borderRight: `1px solid ${borderColor}`,
            backgroundColor: isGlass ? `rgb(${hexToChannels(palette.app)} / 0.45)` : palette.app,
          }}
        >
          <div
            className="h-[5px] w-full rounded-full"
            style={{ backgroundColor: palette.accent }}
          />
          {[0, 1, 2, 3].map((index) => (
            <div
              key={index}
              className="h-[4px] rounded-full"
              style={{
                width: index % 2 === 0 ? '100%' : '72%',
                backgroundColor: palette.line,
              }}
            />
          ))}
        </div>

        {/* Content column with three stacked match-style rows */}
        <div className="flex h-full flex-1 flex-col gap-[6%] p-[6%]">
          <div
            className="h-[6px] w-[42%] rounded-full"
            style={{ backgroundColor: palette.ink, opacity: 0.78 }}
          />
          <div className="flex flex-1 flex-col gap-[6%]">
            {[0, 1, 2].map((index) => (
              <div
                key={index}
                className="flex flex-1 items-center gap-[6%] rounded-[4px] px-[6%]"
                style={{
                  backgroundColor: tileFill,
                  border: `1px solid ${borderColor}`,
                }}
              >
                <div
                  className="h-[10px] w-[2px] shrink-0 rounded-full"
                  style={{
                    backgroundColor: index === 1 ? palette.accent : '#16E5B4',
                  }}
                />
                <div
                  className="h-[4px] rounded-full"
                  style={{
                    width: index === 1 ? '48%' : '62%',
                    backgroundColor: palette.inkMuted,
                    opacity: 0.65,
                  }}
                />
                <div
                  className="ml-auto h-[6px] w-[6px] shrink-0 rounded-full"
                  style={{
                    backgroundColor: index === 1 ? palette.accent : palette.line,
                  }}
                />
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
