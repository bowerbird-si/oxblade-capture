@php($name = 'sky')
@capture($hello)
    Hello, {{ $name }}!
@endcapture
@php($name = 'river')
A: {{ $hello() }}
B: {{ $name }}
