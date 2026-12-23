/** Quiet line art for the brand panel: a heartbeat trace over thin rings. Decorative only. */
export function BrandArt() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 480 640"
      preserveAspectRatio="xMidYMid slice"
      fill="none"
      stroke="currentColor"
      className="pointer-events-none absolute inset-0 size-full"
    >
      <g className="opacity-[0.09]">
        {[90, 150, 210, 270, 330, 390].map((radius) => (
          <circle key={radius} cx="440" cy="90" r={radius} />
        ))}
      </g>
      <path
        className="opacity-30 max-lg:hidden"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
        d="M-10 250H120l14-20 14 20h22l12 16 20-92 24 134 18-58h26l16-24 18 24H490"
      />
    </svg>
  );
}
