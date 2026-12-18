interface BrandLogoProps {
  collapsed?: boolean;
}

export function BrandLogo({ collapsed = false }: BrandLogoProps) {
  return (
    <div className="flex min-w-0 items-center gap-2.5">
      <div
        className="relative flex size-9 shrink-0 items-center justify-center overflow-hidden bg-accent text-accent-ink"
        style={{ clipPath: 'polygon(0 0, 100% 0, 100% 74%, 74% 100%, 0 100%)' }}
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
            className="text-white"
          />
          <path d="M12.3 19.3H23.4" stroke="#0A0B0D" strokeWidth="3" />
        </svg>
      </div>
      {!collapsed && (
        <div className="hidden min-w-0 flex-col xl:flex">
          <span className="font-display text-[21px] font-bold leading-none tracking-[0.06em] text-ink">
            AVENTAS
          </span>
          <span className="mt-1 font-display text-[11px] font-semibold uppercase leading-none tracking-[0.32em] text-accent">
            Companion
          </span>
        </div>
      )}
    </div>
  );
}
