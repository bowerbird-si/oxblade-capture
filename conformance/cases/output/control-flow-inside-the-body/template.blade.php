@capture($row, $items, $show)
    @if ($show)
        <ul>@foreach ($items as $i)<li>{{ $loop->iteration }}:{{ $i }}</li>@endforeach</ul>
    @else
        <p>hidden</p>
    @endif
@endcapture
{{ $row([1, 2], true) }}{{ $row([1], false) }}
