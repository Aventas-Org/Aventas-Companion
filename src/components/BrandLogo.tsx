interface BrandLogoProps {
  collapsed?: boolean;
}

export function BrandLogo({ collapsed = false }: BrandLogoProps) {
  return (
    <div className="flex min-w-0 items-center gap-2.5">
      <div
        className="relative flex size-8 shrink-0 items-center justify-center overflow-hidden rounded-[8px] border border-accent/30 bg-accent/10"
        aria-hidden="true"
      >
        <svg
          width="20"
          height="20"
          viewBox="0 0 29 28"
          fill="none"
          xmlns="http://www.w3.org/2000/svg"
        >
          <path
            d="M4 23L14 4L24 23H19.5L14 12.2L8.5 23H4Z"
            fill="currentColor"
            className="text-ink"
          />
          <path d="M12.3 19.3H23.4" stroke="currentColor" className="text-accent" strokeWidth="3" />
          <path d="M5.2 3.8H10.6" stroke="currentColor" className="text-accent" strokeWidth="2" />
        </svg>
      </div>
      {!collapsed && (
        <div className="hidden min-w-0 flex-col xl:flex">
          <span className="font-display text-[14px] font-bold leading-none tracking-[-0.02em] text-ink">
            AVENTAS
          </span>
          <span className="mt-1 text-[9.5px] font-semibold uppercase tracking-[0.09em] text-ink-muted/80">
            Companion
          </span>
        </div>
      )}
    </div>
  );
}
