@capture($f, $s = 'str', $i = 5, $b = true, $n = null, $a = ['k' => 'v'], $neg = -1, $d = 1.5)
    [{{ $s }}|{{ $i }}|{{ var_export($b, true) }}|{{ $n ?? 'null' }}|{{ $a['k'] }}|{{ $neg }}|{{ $d }}]
@endcapture

A: {{ $f() }}
B: {{ $f('x', 1, false, 0, ['k' => 'z'], 2, 2.5) }}
