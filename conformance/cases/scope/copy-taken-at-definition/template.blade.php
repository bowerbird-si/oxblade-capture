@php($name = 'Ryan')
@capture($hello)
    Hello, {{ $name }}!
@endcapture
@php($name = 'Taylor')
A: {{ $hello() }}
B: {{ $name }}
