/**
 * Drawn here for lack of a picture: Molette ships none of these makers, and
 * downloads nothing. A PNG in the image cache replaces the drawing.
 */

/** An open-ear headset: a band behind the neck, a hook and a pad per ear. */
export function OpenEarRender({ name }: { name: string }) {
  return (
    <svg
      role="img"
      aria-label={name}
      viewBox="0 0 220 200"
      className="w-52 animate-in duration-300 fade-in-0"
      fill="none"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M52 104C44 190 176 190 168 104" stroke="#6f7a83" strokeWidth="7" />
      <path
        d="M54 100C50 172 170 172 166 100"
        stroke="#a3afb8"
        strokeWidth="1.5"
        opacity="0.6"
      />
      <Side />
      <g transform="matrix(-1 0 0 1 220 0)">
        <Side />
      </g>
    </svg>
  )
}

function Side() {
  return (
    <>
      <path d="M52 100C34 44 62 24 78 72" stroke="#87939c" strokeWidth="8" />
      <rect x="40" y="90" width="22" height="42" rx="8" fill="#5b656d" />
      <rect x="40" y="118" width="22" height="14" rx="6" fill="#1d2023" />
      <rect x="67" y="68" width="22" height="34" rx="10" fill="#2a2e32" />
      <rect x="71" y="73" width="8" height="22" rx="4" fill="#4a5158" />
    </>
  )
}

/** A clip-on wireless microphone. */
export function ClipMicrophoneRender({ name }: { name: string }) {
  return (
    <svg
      role="img"
      aria-label={name}
      viewBox="0 0 220 200"
      className="w-52 animate-in duration-300 fade-in-0"
    >
      <rect x="66" y="56" width="88" height="88" rx="26" fill="#3a3f45" />
      <rect x="69" y="59" width="82" height="82" rx="23" fill="#24272b" />
      <circle cx="110" cy="100" r="25" fill="#16181a" stroke="#4a5158" />
      {[-12, -4, 4, 12].flatMap((x) =>
        [-12, -4, 4, 12].map((y) => (
          <circle key={`${x},${y}`} cx={110 + x} cy={100 + y} r="1.8" fill="#6f7a83" />
        ))
      )}
    </svg>
  )
}
