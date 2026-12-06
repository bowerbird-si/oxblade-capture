@capture($hello, $name)
    Hello, {{ $name }}!
@endcapture
@php($m = ['a' => $hello, 'b' => 'x'])
A: {{ $m['a']('M') }}|B: {{ $m['b'] }}
