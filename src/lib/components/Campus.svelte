<svg viewBox="0 0 512 260" width="512" height="260" aria-hidden="true" focusable="false">
  <defs>
    <pattern id="shade" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(29)">
      <path d="M0 0V5" stroke="#bfa28b" stroke-opacity=".42" stroke-width="1.4"/>
    </pattern>
    <g id="arch">
      <path d="M0 280V100a30 35 0 0 1 60 0v180M7 280V101a26 35 0 0 1 26-35" />
      <path d="M7 280V101a26 35 0 0 1 26-35Q0 64 0 100v180z" fill="url(#shade)" stroke="none"/>
    </g>
  </defs>
  <circle cx="356" cy="83" r="54" fill="#f7b27e"/>
  <g fill="none" stroke-linejoin="round" stroke-linecap="round">
    <path d="M0 165L73 150 110 156 206 133 251 142 358 112 439 125 512 107V260H0Z" fill="#2B2726" stroke="#645043"/>
    <path d="M0 193L130 174 318 189 436 166 512 171V260H0Z" fill="#242222" stroke="#745b4c"/>
    <g stroke="#daa67e" stroke-width="1.1">
      <path d="M-2 111L516 12M-2 118L516 19M-2 135L516 36" />
      <path d="M-2 118L516 19V37L-2 136Z" fill="url(#shade)"/>
      {#each [0,1,2,3,4,5,6] as index}
        <use href="#arch" x={8+index*73} y={74-index*14}/>
      {/each}
      <path d="M97 71q8-2 14 4 4-9 15-10M146 46q7 0 10 4 3-6 11-7"/>
    </g>
  </g>
</svg>
<style>
  svg{width:100%;height:auto;display:block}
</style>
