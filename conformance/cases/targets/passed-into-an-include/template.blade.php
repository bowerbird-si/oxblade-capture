@capture($hello, $name)
    Hello, {{ $name }}!
@endcapture
@include('p', ['hello' => $hello, 'who' => 'inc'])
