@capture($f)
    [{{ isset($later) ? $later : 'missing' }}]
@endcapture
@php($later = 'now')
{{ $f() }}
