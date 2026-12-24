function out = ricemath_viewfactor_uncertain(name, varargin)
    % RICEMATH_VIEWFACTOR_UNCERTAIN Call a view factor with value and std_dev structs.
    % Copyright (c) 2026 Kevin J. Rice
    % A struct with the fields value and std_dev is one measured input. A plain
    % number is exact. The inputs count as independent. The formulas run in the
    % C library (propagate gateway); nothing is written again here.
    % An Uncertain handle of the RiceMath uncertain library is a plain double in
    % MATLAB and cannot be recognized.
    count = numel(varargin);
    x = zeros(1, count);
    u = zeros(1, count);
    for k = 1:count
        [x(k), u(k)] = read_input(name, varargin{k}, k);
    end
    if strcmp(name, 'shielded_plates_exchange') && u(4) ~= 0
        error('ricemath:viewfactor:invalid_input', 'shields must be a plain count');
    end
    [res, err] = ricemath_viewfactor_mex('propagate', name, x, u);
    if ~isempty(err)
        error(['ricemath:viewfactor:' err.kind_name], '%s: %s', err.field, err.reason);
    end
    kind = mod(res.note, 256);
    position = floor(res.note / 256);
    label = input_label(res.labels, position);
    if kind == 2
        error('ricemath:viewfactor:no_value', 'no value: %s: the result is unavailable%s', ...
              name, label);
    end
    if kind == 1
        warning('ricemath:viewfactor:near_limit', '%s: near_limit%s', name, label);
    end
    out = struct('value', res.value, 'std_dev', res.std_dev, ...
                 'gradient', res.gradient, 'unavailable', struct());
end

function [value, spread] = read_input(name, item, position)
    % READ_INPUT Return the value and std_dev of one argument.
    spread = 0;
    if isstruct(item)
        if ~isscalar(item)
            error('ricemath:viewfactor:invalid_input', ...
                  '%s: argument %d: an array of structs is not supported', name, position);
        end
        names = sort(fieldnames(item));
        if ~isequal(names(:)', {'std_dev', 'value'})
            error('ricemath:viewfactor:invalid_input', ...
                  '%s: argument %d: a struct has the fields value and std_dev only', ...
                  name, position);
        end
        spread = item.std_dev;
        if ~valid_spread(spread)
            error('ricemath:viewfactor:invalid_input', ...
                  'std_dev of argument %d must be finite and not negative', position);
        end
        item = item.value;
    end
    if ~isnumeric(item) || ~isreal(item) || ~isscalar(item) || issparse(item)
        error('ricemath:viewfactor:invalid_input', ...
              '%s: argument %d: an uncertain call needs real scalar numbers', name, position);
    end
    value = double(item);
    spread = double(spread);
end

function text = input_label(labels, position)
    % INPUT_LABEL Return the text " at input <name>" for a note position, or empty text.
    text = '';
    if position >= 1 && position <= numel(labels)
        text = [' at input ' labels{position}];
    elseif position >= 1
        text = sprintf(' at input %d', position);
    end
end

function ok = valid_spread(spread)
    % VALID_SPREAD True for a real finite scalar that is not negative.
    ok = isnumeric(spread) && isreal(spread) && isscalar(spread);
    ok = ok && isfinite(spread) && spread >= 0;
end
